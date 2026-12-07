//! Typing at desktop timing, without a desktop.

use dioxus::dioxus_core::{AttributeValue, ElementId, Mutation, Mutations};
use dioxus::prelude::*;
use dioxus_html::{
    set_event_converter, PlatformEventData, SerializedFormData, SerializedHtmlEventConverter,
    SerializedKeyboardData,
};
use std::{any::Any, rc::Rc};

/// How many renders [`LateHost::settle`] allows for effects to run and their writes to
/// render before it gives up on the app settling.
const SETTLE_ROUNDS: usize = 32;

/// A text field as the host keeps it: the text it shows and where its caret is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostField {
    serial: usize,
    id: ElementId,
    text: String,
    caret: usize,
    writes: usize,
    listens: bool,
    checkable: bool,
}

impl HostField {
    /// The text the field shows.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The caret, in characters from the start of the text.
    #[must_use]
    pub fn caret(&self) -> usize {
        self.caret
    }

    /// The `value` writes the field has received since the render that created it,
    /// including writes of the text it already showed.
    #[must_use]
    pub fn writes(&self) -> usize {
        self.writes
    }

    /// Listens for typing, and is not a checkbox or radio button, whose `value` is
    /// what it submits rather than text anyone types.
    fn is_field(&self) -> bool {
        self.listens && !self.checkable
    }

    /// The byte offset of the character `chars` characters from the start.
    fn offset(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(at, _)| at)
    }

    /// Edit the text as the key's default action does: typing inserts at the caret,
    /// Backspace and Delete remove the character before or after it. False for a key
    /// that edits nothing here.
    fn edit(&mut self, key: &Key) -> bool {
        match key {
            Key::Character(typed) => {
                let at = self.offset(self.caret);
                self.text.insert_str(at, typed);
                self.caret += typed.chars().count();
                true
            }
            Key::Backspace if self.caret > 0 => {
                self.caret -= 1;
                let at = self.offset(self.caret);
                self.text.remove(at);
                true
            }
            Key::Delete if self.caret < self.text.chars().count() => {
                let at = self.offset(self.caret);
                self.text.remove(at);
                true
            }
            _ => false,
        }
    }

    /// What the Dioxus interpreter does with a `value` write: a field showing other text
    /// takes it and, as browsers do, moves its caret to the end; a removed `value`
    /// empties the field.
    fn write(&mut self, value: Option<&str>) {
        self.writes += 1;
        let value = value.unwrap_or_default();
        if self.text != value {
            value.clone_into(&mut self.text);
            self.caret = self.text.chars().count();
        }
    }
}

/// A Dioxus app driven the way a desktop webview drives it while someone types.
///
/// Each key changes the focused field in the host and reaches Rust at once, as Dioxus
/// desktop sends events synchronously, but the render it causes is applied only after
/// the next key, as Dioxus desktop applies edits on the following animation frame. A
/// field that writes back the text it was given loses typing and its caret under this
/// host, as it does on a real desktop when keys come faster than frames:
///
/// ```
/// use fc_dioxus::{prelude::*, testing::LateHost};
///
/// fn app() -> Element {
///     rsx! { Input { aria_label: "Name", default_value: "hello world" } }
/// }
///
/// let mut host = LateHost::new(app);
/// assert!(host.focus(0));
/// host.set_caret(5);
/// host.type_text(", big");
/// host.settle();
/// let field = host.field();
/// assert_eq!(field.map(|f| (f.text(), f.caret())), Some(("hello, big world", 10)));
/// assert_eq!(field.map(|f| f.writes()), Some(0));
/// ```
///
/// Fields are the elements with an `input` or `change` listener and no `checked`
/// attribute, found in the edits the app renders. A field removed along with an ancestor stays listed until its element id
/// is used again; [`LateHost::fields`] lists them in the order they were created.
///
/// It installs the event converter Dioxus desktop uses, which is global: run it in a
/// test binary that renders through no other host.
pub struct LateHost {
    dom: VirtualDom,
    fields: Vec<HostField>,
    created: usize,
    focus: Option<usize>,
    pending: Vec<Mutations>,
}

impl LateHost {
    /// Build `app` and apply its first render at once, as a page loads before anyone
    /// types into it.
    #[must_use]
    pub fn new(app: fn() -> Element) -> Self {
        Self::from_dom(VirtualDom::new(app))
    }

    /// Drive an already created `dom`, such as one made with props.
    #[must_use]
    pub fn from_dom(dom: VirtualDom) -> Self {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let mut host = Self {
            dom,
            fields: Vec::new(),
            created: 0,
            focus: None,
            pending: Vec::new(),
        };
        let build = host.dom.rebuild_to_vec();
        host.apply(&build);
        host.settle();
        host
    }

    /// The app's virtual DOM, to inspect state between keys.
    pub fn dom(&mut self) -> &mut VirtualDom {
        &mut self.dom
    }

    /// The text fields on screen, in the order they were created.
    pub fn fields(&self) -> impl Iterator<Item = &HostField> {
        self.fields.iter().filter(|field| field.is_field())
    }

    /// Focus the field at `index` in [`LateHost::fields`], with the caret at the end of
    /// its text. False when there is no such field.
    pub fn focus(&mut self, index: usize) -> bool {
        let found = self.fields().nth(index).map(|field| field.serial);
        if let Some(serial) = found {
            self.focus = Some(serial);
            let end = self.field().map(|field| field.text.chars().count());
            if let (Some(end), Some(field)) = (end, self.focused_mut()) {
                field.caret = end;
            }
        }
        found.is_some()
    }

    /// The focused field, while it is on screen.
    #[must_use]
    pub fn field(&self) -> Option<&HostField> {
        let serial = self.focus?;
        self.fields
            .iter()
            .find(|field| field.serial == serial && field.is_field())
    }

    /// Put the focused field's caret at `caret` characters from the start, as a click
    /// in the text does.
    pub fn set_caret(&mut self, caret: usize) {
        if let Some(field) = self.focused_mut() {
            field.caret = caret.min(field.text.chars().count());
        }
    }

    /// Type `text` into the focused field, one key per character, each at desktop
    /// timing.
    pub fn type_text(&mut self, text: &str) {
        for typed in text.chars() {
            self.press(Key::Character(typed.to_string()));
        }
    }

    /// Press `key` in the focused field at desktop timing. Unless a `keydown` handler
    /// prevents it, a character is typed at the caret and Backspace and Delete remove
    /// one, each followed by an `input` event; other keys, such as Enter in a field
    /// whose app sends on it, or an arrow the app handles, edit nothing.
    pub fn press(&mut self, key: Key) {
        let Some(id) = self.field().map(|field| field.id) else {
            return;
        };
        let pressed = key.clone();
        let keydown = SerializedKeyboardData::new(
            key,
            Code::Unidentified,
            Location::Standard,
            false,
            Modifiers::empty(),
            false,
        );
        if self.dispatch("keydown", Box::new(keydown), id) {
            let edited = self
                .focused_mut()
                .and_then(|field| field.edit(&pressed).then(|| field.text.clone()));
            if let Some(text) = edited {
                self.dispatch(
                    "input",
                    Box::new(SerializedFormData::new(text, Vec::new())),
                    id,
                );
            }
        }
        self.next_frame();
    }

    /// Fire `change` on the focused field, as a browser does when a field whose text
    /// changed loses focus, at desktop timing.
    pub fn commit(&mut self) {
        let Some((id, text)) = self.field().map(|field| (field.id, field.text.clone())) else {
            return;
        };
        self.dispatch(
            "change",
            Box::new(SerializedFormData::new(text, Vec::new())),
            id,
        );
        self.next_frame();
    }

    /// Apply every render still on its way, then render and apply until the app
    /// settles, so effects and the writes they cause have landed.
    pub fn settle(&mut self) {
        for mutations in std::mem::take(&mut self.pending) {
            self.apply(&mutations);
        }
        let mut quiet = 0;
        for _ in 0..SETTLE_ROUNDS {
            self.dom.process_events();
            let render = self.dom.render_immediate_to_vec();
            quiet = if render.edits.is_empty() {
                quiet + 1
            } else {
                0
            };
            self.apply(&render);
            if quiet > 1 {
                break;
            }
        }
    }

    /// The frame after an event: the renders of earlier events land only now, after
    /// this one changed the field, and this event's render waits for the next.
    fn next_frame(&mut self) {
        for mutations in std::mem::take(&mut self.pending) {
            self.apply(&mutations);
        }
        let render = self.dom.render_immediate_to_vec();
        self.pending.push(render);
    }

    /// Dispatch a bubbling event to `id`, as Dioxus desktop does; false when a handler
    /// prevented its default action.
    fn dispatch(&mut self, name: &str, data: Box<dyn Any>, id: ElementId) -> bool {
        let event = Event::new(Rc::new(PlatformEventData::new(data)) as Rc<dyn Any>, true);
        self.dom.runtime().handle_event(name, event.clone(), id);
        event.default_action_enabled()
    }

    fn focused_mut(&mut self) -> Option<&mut HostField> {
        let serial = self.focus?;
        self.fields
            .iter_mut()
            .find(|field| field.serial == serial && field.is_field())
    }

    /// The field record for `id`, created for an element first seen in this render.
    fn record(&mut self, id: ElementId) -> Option<&mut HostField> {
        if !self.fields.iter().any(|field| field.id == id) {
            self.created += 1;
            self.fields.push(HostField {
                serial: self.created,
                id,
                text: String::new(),
                caret: 0,
                writes: 0,
                listens: false,
                checkable: false,
            });
        }
        self.fields.iter_mut().find(|field| field.id == id)
    }

    fn apply(&mut self, mutations: &Mutations) {
        let mut created = Vec::new();
        for edit in &mutations.edits {
            match edit {
                Mutation::LoadTemplate { id, .. }
                | Mutation::AssignId { id, .. }
                | Mutation::CreatePlaceholder { id }
                | Mutation::CreateTextNode { id, .. } => {
                    // The id now names a new node; whatever it named is gone.
                    self.fields.retain(|field| field.id != *id);
                    created.push(*id);
                }
                Mutation::Remove { id } | Mutation::ReplaceWith { id, .. } => {
                    self.fields.retain(|field| field.id != *id);
                }
                Mutation::SetAttribute {
                    name: "value",
                    ns: None,
                    value,
                    id,
                } => {
                    let value = match value {
                        AttributeValue::Text(text) => Some(text.as_str()),
                        AttributeValue::None => None,
                        _ => continue,
                    };
                    let new = created.contains(id);
                    if let Some(field) = self.record(*id) {
                        if new {
                            value.unwrap_or_default().clone_into(&mut field.text);
                            field.caret = field.text.chars().count();
                        } else {
                            field.write(value);
                        }
                    }
                }
                Mutation::SetAttribute {
                    name: "checked",
                    id,
                    ..
                } => {
                    if let Some(field) = self.record(*id) {
                        field.checkable = true;
                    }
                }
                Mutation::NewEventListener { name, id } if name == "input" || name == "change" => {
                    if let Some(field) = self.record(*id) {
                        field.listens = true;
                    }
                }
                Mutation::RemoveEventListener { name, id }
                    if name == "input" || name == "change" =>
                {
                    if let Some(field) = self.record(*id) {
                        field.listens = false;
                    }
                }
                _ => {}
            }
        }
    }
}
