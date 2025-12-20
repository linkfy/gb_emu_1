// Planning: MMU has input status on memory 
// Get status to decode it

#[derive(Copy, Clone, Debug, Default)]
pub struct JoypadState {
    pub right: bool,
    pub left: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
    pub select: bool,
    pub start: bool, 
}

#[derive(Copy, Clone, Debug)]
pub enum Button {
    Right, Left, Up, Down, A, B, Select, Start
}

impl JoypadState {

    pub fn set(&mut self, btn: Button, pressed: bool) {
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
}


