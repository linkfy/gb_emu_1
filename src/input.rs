// Planning: MMU has input status on memory 
// Get status to decode it

pub struct Joystick {
    pub right: bool,
    pub left: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
    pub select: bool,
    pub start: bool, 

    select_buttons: bool,
    select_dpad: bool,
}

#[derive(Copy, Clone, Debug)]
pub enum Button {
    Right, Left, Up, Down, A, B, Select, Start
}

impl Joystick {
    pub fn new() -> Joystick {
        Self {
            right: false, left: false, up: false, down: false, 
            a: false, b: false, select: false, start: false, 
            select_buttons: false, select_dpad: false
        }
    }

    pub fn set_selected_from_memory(&mut self, bits: u8) {
        // 0 Means selected in real hardware
        self.select_buttons =   (bits & 0b0010_0000) == 0;
        self.select_dpad =      (bits & 0b0001_0000) == 0;
        
    }

    pub fn set_button(&mut self, btn: Button, pressed: bool) {
        match btn {
            
            Button::A => self.a = pressed,
            Button::B => self.b = pressed,
            Button::Select => self.select= pressed,
            Button::Start => self.start = pressed,
            Button::Right => self.right = pressed,
            Button::Left => self.left = pressed,
            Button::Up => self.up = pressed,
            Button::Down => self.down = pressed,

        } 
    }

    pub fn read(&self) -> u8 {
        let mut r = 0b1111_1111; // First all is disabled 
        
        // Bit selected = Bit set to 0
        if self.select_buttons  { r &= !0b0010_0000; }
        if self.select_dpad     { r &= !0b0001_0000; }

        if self.select_buttons {
            if self.start   { r &= !0b0000_1000; }
            if self.select  { r &= !0b0000_0100; }
            if self.b       { r &= !0b0000_0010; }
            if self.a       { r &= !0b0000_0001; }
        }

        if self.select_dpad {
            if self.down    { r &= !0b0000_1000; }
            if self.up      { r &= !0b0000_0100; }
            if self.left    { r &= !0b0000_0010; }
            if self.right   { r &= !0b0000_0001; }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

}

