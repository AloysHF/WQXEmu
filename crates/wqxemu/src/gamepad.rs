use gilrs::{Button, Gamepad, Gilrs};
use wqxemu_core::RetroPadButton;

pub(super) fn open() -> Option<Gilrs> {
    match Gilrs::new() {
        Ok(gilrs) => Some(gilrs),
        Err(error) => {
            log::warn!("Could not initialize gamepads: {error}");
            None
        }
    }
}

pub(super) fn poll(gilrs: &mut Gilrs) -> Option<Gamepad<'_>> {
    while gilrs.next_event().is_some() {}
    gilrs.inc();
    gilrs.gamepads().next().map(|(_, pad)| pad)
}

pub(super) fn button(button: RetroPadButton) -> Button {
    match button {
        RetroPadButton::Up => Button::DPadUp,
        RetroPadButton::Down => Button::DPadDown,
        RetroPadButton::Left => Button::DPadLeft,
        RetroPadButton::Right => Button::DPadRight,
        // RetroPad uses the SNES face-button positions.
        RetroPadButton::A => Button::East,
        RetroPadButton::B => Button::South,
        RetroPadButton::X => Button::North,
        RetroPadButton::Y => Button::West,
        RetroPadButton::L => Button::LeftTrigger,
        RetroPadButton::R => Button::RightTrigger,
        RetroPadButton::Select => Button::Select,
        RetroPadButton::Start => Button::Start,
        RetroPadButton::L3 => Button::LeftThumb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_buttons_follow_retropad_positions() {
        assert_eq!(button(RetroPadButton::A), Button::East);
        assert_eq!(button(RetroPadButton::B), Button::South);
        assert_eq!(button(RetroPadButton::X), Button::North);
        assert_eq!(button(RetroPadButton::Y), Button::West);
    }
}
