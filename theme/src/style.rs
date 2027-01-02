//! The widgets' character: `style` resolved to the text roles, control sizes and shapes each widget reads.

use crate::knobs::{Caps, Style};

/// A text role; every text a widget or a screen draws is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    /// The micro-label over a value or a group.
    Eyebrow,
    /// Counts, versions, notes, the status bar.
    Meta,
    /// Badges, chips, keys.
    Tag,
    /// What a field holds: typed text, a placeholder, a search.
    Field,
    Hint,
    Body,
    /// What a row leads with: an item's name, a menu's or a list's option, a select's value.
    Name,
    /// A group's title in a page's own list, a mods' category: a `Heading` unless the style sets it apart.
    Group,
    /// A button's caption; its size follows the button's.
    Label,
    /// A section's title.
    Heading,
    /// A card's or a total's lead line, between a heading and a title.
    Lead,
    Title,
    /// A window's or a clock's headline, between a title and a figure.
    Headline,
    /// A page's hero title.
    Display,
    /// A big number: a stat, a clock.
    Figure,
    /// Data, never in capitals, in mono whatever the style: a path, an id, a version, a command.
    Code,
}

/// A text role as drawn; `size` is named at the style's body. No GPUI types: the theme crate will own it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub size: f32,
    pub weight: f32,
    pub mono: bool,
    pub caps: bool,
    /// ems between letters.
    pub tracking: f32,
    /// The line's height in its size.
    pub leading: f32,
}

/// A control size's height and caption, px at the style's body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Control {
    pub height: f32,
    pub text: f32,
}

/// A face per text role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Types {
    pub eyebrow: Type,
    pub meta: Type,
    pub tag: Type,
    pub field: Type,
    pub hint: Type,
    pub body: Type,
    pub name: Type,
    pub group: Type,
    pub label: Type,
    pub heading: Type,
    pub lead: Type,
    pub title: Type,
    pub headline: Type,
    pub display: Type,
    pub figure: Type,
    pub code: Type,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Character {
    /// px of the body every text step is named at.
    pub body: f32,
    pub types: Types,
    /// A standalone dialog title and the tighter title in a bar.
    pub dialog_title: Text,
    pub dialog_bar: Text,
    /// Prose in a compact notice, not a field hint in mono.
    pub note: Text,
    /// A name in a narrow sidebar or multi-column list.
    pub compact_name: Text,
    /// By `Size`: small, medium, large.
    pub controls: [Control; 3],
    /// px of a web field by `Size`; the native kit's keep to `controls`.
    pub fields: [f32; 3],
    /// px of a segmented control and of an off-on pair.
    pub compact: f32,
    /// The current option filled with the accent, not washed in it; a switch is an off-on pair.
    pub solid_pick: bool,
    /// Badges are pills, else they take the radius.
    pub pills: bool,
    /// A stepped slider is a row of ticks.
    pub ticks: bool,
    /// A featured panel has accent corners.
    pub brackets: bool,
    /// A tour outlines its target, unless a tour or a step says otherwise.
    pub tour_ring: bool,
}

const fn face(size: f32, weight: f32, mono: bool, caps: bool, tracking: f32, leading: f32) -> Type {
    Type { size, weight, mono, caps, tracking, leading }
}
const fn control(height: f32, text: f32) -> Control {
    Control { height, text }
}

// Segoe UI maps 500 to Semibold and 650 to Bold in DirectWrite.
const BODY: Type = face(14., 400., false, false, 0., 20. / 14.);
const HEADING: Type = Type { weight: 600., ..BODY };
const CAPTION: Type = face(12., 400., false, false, 0., 16. / 12.);
const COMPACT: Type = face(13., 400., false, false, 0., 18. / 13.);

const SOFT: Character = Character {
    body: BODY.size,
    dialog_title: Text::Title,
    dialog_bar: Text::Lead,
    note: Text::Hint,
    compact_name: Text::Hint,
    types: Types {
        eyebrow: Type { weight: 600., caps: true, tracking: 0.08, ..CAPTION },
        meta: CAPTION,
        tag: Type { weight: 600., ..CAPTION },
        field: BODY,
        hint: COMPACT,
        body: BODY,
        name: BODY,
        group: HEADING,
        label: Type { weight: 600., ..COMPACT },
        heading: HEADING,
        lead: face(16., 600., false, false, -0.01, 22. / 16.),
        title: face(20., 600., false, false, -0.01, 26. / 20.),
        headline: face(24., 600., false, false, -0.01, 30. / 24.),
        display: face(36., 700., false, false, -0.02, 42. / 36.),
        figure: face(28., 600., false, false, -0.01, 32. / 28.),
        code: Type { mono: true, ..CAPTION },
    },
    controls: [control(32., COMPACT.size), control(34., COMPACT.size), control(36., COMPACT.size)],
    fields: [34., 40., 48.],
    compact: 34.,
    solid_pick: false,
    pills: true,
    ticks: false,
    brackets: false,
    tour_ring: true,
};

/// The `hud` preset's, at a 14 px body: names in capitals, metadata in mono.
const HUD: Character = Character {
    body: 14.,
    dialog_title: Text::Lead,
    dialog_bar: Text::Heading,
    note: Text::Body,
    compact_name: Text::Name,
    types: Types {
        eyebrow: face(10.5, 500., true, true, 0., 1.3),
        meta: face(11., 500., true, true, 0., 1.4),
        tag: face(10.5, 700., true, true, 0., 1.3),
        field: face(12.5, 400., true, false, 0., 1.4),
        hint: face(11., 400., true, false, 0., 1.45),
        body: face(14., 400., false, false, 0., 1.5),
        name: face(14., 600., false, true, 0., 1.3),
        group: face(13., 700., false, true, 0.16, 1.3),
        label: face(12.5, 700., false, true, 0.14, 1.3),
        heading: face(13., 700., false, true, 0.16, 1.3),
        lead: face(16., 700., false, true, 0.1, 1.25),
        title: face(20., 700., false, true, 0.1, 1.2),
        headline: face(24., 700., false, true, 0.08, 1.15),
        display: face(56., 700., false, true, 0.04, 1.1),
        figure: face(42., 700., true, false, 0., 1.1),
        code: face(12., 500., true, false, 0., 1.45),
    },
    controls: [control(26., 11.), control(30., 12.), control(38., 12.5)],
    fields: [30., 38., 44.],
    compact: 24.,
    solid_pick: true,
    pills: false,
    ticks: true,
    brackets: true,
    tour_ring: true,
};

/// The `hud` preset's with only its captions in capitals: names bold in sentence case, hints in the text face; a page's
/// own lists' group titles (`Group`) keep theirs.
const HUD_PLAIN: Character = Character {
    types: Types {
        eyebrow: face(10., 700., true, true, 0.08, 1.3),
        tag: face(10., 700., true, true, 0.06, 1.3),
        hint: face(11.5, 400., false, false, 0., 1.45),
        name: face(13., 600., false, false, 0., 1.3),
        label: face(10.5, 700., true, true, 0.06, 1.3),
        heading: face(13., 700., false, false, 0., 1.3),
        ..HUD.types
    },
    ..HUD
};

impl Character {
    /// `caps` matters to the HUD only: the web's style has no capitals to take away.
    pub fn of(style: Style, caps: Caps) -> Self {
        match (style, caps) {
            (Style::Soft, _) => SOFT,
            (Style::Hud, Caps::All) => HUD,
            (Style::Hud, Caps::Captions) => HUD_PLAIN,
        }
    }

    /// Its heights `k` times as large; a caption's size is a text step, which `Metrics` scales.
    pub(crate) fn scaled(self, k: f32) -> Self {
        Self {
            controls: self.controls.map(|control| Control { height: control.height * k, ..control }),
            fields: self.fields.map(|height| height * k),
            compact: self.compact * k,
            ..self
        }
    }

    pub fn of_text(&self, role: Text) -> Type {
        let t = &self.types;
        match role {
            Text::Eyebrow => t.eyebrow,
            Text::Meta => t.meta,
            Text::Tag => t.tag,
            Text::Field => t.field,
            Text::Hint => t.hint,
            Text::Body => t.body,
            Text::Name => t.name,
            Text::Group => t.group,
            Text::Label => t.label,
            Text::Heading => t.heading,
            Text::Lead => t.lead,
            Text::Title => t.title,
            Text::Headline => t.headline,
            Text::Display => t.display,
            Text::Figure => t.figure,
            Text::Code => t.code,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_mono_and_lowercase_in_every_style_and_the_steps_grow_in_order() {
        for (style, caps) in [(Style::Soft, Caps::All), (Style::Hud, Caps::All), (Style::Hud, Caps::Captions)] {
            let character = Character::of(style, caps);
            let code = character.of_text(Text::Code);
            assert!(code.mono && !code.caps, "{style:?} {caps:?}");
            let sizes = [Text::Heading, Text::Lead, Text::Title, Text::Headline, Text::Display].map(|role| character.of_text(role).size);
            assert!(sizes.is_sorted_by(|a, b| a < b), "{style:?} {caps:?}: {sizes:?}");
        }
    }

    #[test]
    fn plain_caps_set_names_apart_from_the_lists_and_leave_the_default_as_it_was() {
        let (all, plain) = (Character::of(Style::Hud, Caps::All), Character::of(Style::Hud, Caps::Captions));
        assert_eq!(all.types.group, all.types.heading, "the default's group titles are its headings");
        assert!(all.types.name.caps && !plain.types.name.caps);
        assert_eq!(plain.types.group, all.types.group, "a category keeps its capitals");
        assert!(plain.types.label.caps && plain.types.eyebrow.caps && plain.types.tag.caps);
        assert_eq!(Character::of(Style::Soft, Caps::Captions), Character::of(Style::Soft, Caps::All));
    }
}
