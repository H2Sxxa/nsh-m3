use nsh_core::{Color, prelude::dark};

pub(crate) struct Palette {
    pub primary: Color,
    pub on_primary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub outline: Color,
}

const LIGHT: Palette = Palette {
    primary: Color(0x5146_a5ff),
    on_primary: Color(0xffff_ffff),
    secondary_container: Color(0xe7e0_ffff),
    on_secondary_container: Color(0x302a_4bff),
    outline: Color(0x7775_82ff),
};

const DARK: Palette = Palette {
    primary: Color(0xc7bf_ffff),
    on_primary: Color(0x2416_71ff),
    secondary_container: Color(0x4841_63ff),
    on_secondary_container: Color(0xe7e0_ffff),
    outline: Color(0x9995_a5ff),
};

pub(crate) fn palette() -> &'static Palette {
    if dark() { &DARK } else { &LIGHT }
}
