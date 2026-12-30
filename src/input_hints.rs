use gizlet_device_input::{BUTTONS, Button, InputConfig, KEYS, POSITIONS};
use std::borrow::Cow;

/// Labels for the physical bindings used by the same Input that reads controls.
pub struct InputHints {
    pad: [&'static str; BUTTONS],
    keyboard: [&'static str; BUTTONS],
    pub keyboard_active: bool,
}

impl InputHints {
    pub fn new(config: &InputConfig) -> Self {
        Self {
            pad: config.gamepad.each_ref().map(|bindings| {
                bindings
                    .first()
                    .map_or("--", |&index| match POSITIONS[index] {
                        "east" => "A",
                        "south" => "B",
                        "north" => "X",
                        "west" => "Y",
                        "left_shoulder" => "L1",
                        "right_shoulder" => "R1",
                        "left_trigger" => "L2",
                        "right_trigger" => "R2",
                        "left_stick" => "L3",
                        "right_stick" => "R3",
                        "back" => "SEL",
                        "start" => "START",
                        "dpad_up" => "D-Up",
                        "dpad_down" => "D-Down",
                        "dpad_left" => "D-Left",
                        "dpad_right" => "D-Right",
                        position => position,
                    })
            }),
            keyboard: std::array::from_fn(|index| {
                config.keyboard[index].first().map_or("--", |&key| {
                    let name = KEYS[key];
                    match name {
                        "Backspace" => "Bksp",
                        "BracketLeft" => "[",
                        "BracketRight" => "]",
                        "Backslash" => "\\",
                        "Semicolon" => ";",
                        "Quote" => "'",
                        "Backquote" => "`",
                        "Minus" => "-",
                        "Equal" => "=",
                        "Comma" => ",",
                        "Period" => ".",
                        "Slash" => "/",
                        "ShiftLeft" => "LShift",
                        "ShiftRight" => "RShift",
                        "ControlLeft" => "LCtrl",
                        "ControlRight" => "RCtrl",
                        "AltLeft" => "LAlt",
                        "AltRight" => "RAlt",
                        "MetaLeft" => "LMeta",
                        "MetaRight" => "RMeta",
                        _ => name
                            .strip_prefix("Key")
                            .or_else(|| name.strip_prefix("Digit"))
                            .or_else(|| name.strip_prefix("Arrow"))
                            .unwrap_or(name),
                    }
                })
            }),
            keyboard_active: false,
        }
    }

    /// Substitute authored button references in a single pass.
    pub fn render<'a>(&self, template: &'a str) -> Cow<'a, str> {
        if !template.contains('@') {
            return Cow::Borrowed(template);
        }
        let labels = if self.keyboard_active {
            &self.keyboard
        } else {
            &self.pad
        };
        let mut output = String::with_capacity(template.len());
        let mut rest = template;
        while let Some((prefix, token)) = rest.split_once('@') {
            output.push_str(prefix);
            if let Some((name, tail)) = token.split_once('@') {
                if let Some(button) = Button::ALL.iter().find(|b| b.name() == name) {
                    output.push_str(labels[*button as usize]);
                    rest = tail;
                    continue;
                }
            }
            output.push('@');
            rest = token;
        }
        output.push_str(rest);
        Cow::Owned(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizlet_device_input::{Mapped, Pad, Raw, position_index};

    #[test]
    fn resolved_config_drives_controls_and_hints() {
        let mut config = InputConfig::parse(
            r#"{
            "version": 1,
            "keyboard": {"x": ["KeyF"], "y": []},
            "gamepad": {"x": ["west"], "y": ["north"], "a": ["dpad_left"]}
        }"#,
        )
        .unwrap();
        config.swap_ab(true);
        let mut pad = Pad::default();
        pad.buttons[position_index("west").unwrap()] = true;
        let frame: Mapped = config.resolve(&Raw {
            pads: vec![pad],
            ..Raw::default()
        });
        assert_ne!(frame.bits() & Button::X.bit(), 0);
        assert_eq!(frame.bits() & Button::Y.bit(), 0);
        let mut hints = InputHints::new(&config);
        assert_eq!(
            hints.render("@x@ 进食 / @y@ 吼叫 / @a@"),
            "Y 进食 / X 吼叫 / D-Left"
        );
        hints.keyboard_active = true;
        assert_eq!(hints.render("@x@ / @y@"), "F / --");
    }

    #[test]
    fn fallback_ab_swap_does_not_swap_xy() {
        let mut config = InputConfig::default();
        config.swap_ab(true);
        let hints = InputHints::new(&config);
        assert_eq!(hints.render("@a@ / @b@ / @x@ / @y@"), "B / A / X / Y");
        assert_eq!(hints.render("A pride"), "A pride");
    }
}
