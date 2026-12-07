//! The clipboard's text calls under both of NSH's names: NSH 0.8 says `set_clipboard` and
//! `clipboard_string`, the nightly (and 0.9) says `set_clipboard_text` and `clipboard_text`
//! (NSH #4252). The app builds on both: `cargo test` and releases on 0.8 from crates.io, and
//! `nsh run` with the nightly CLI on the nightly's crates.
//!
//! Each function looks the name up in a glob import of NSH's prelude in an inner block (only
//! the name: the arguments stay outside, where the prelude's `text` cannot shadow them). A
//! glob in a block shadows the names of the module around it, so the call goes to NSH's
//! function when the prelude has that name, and to the other name's stand-in in `names`
//! below when it does not. One of each pair is never called on a given NSH; an NSH with
//! neither name of a pair would send the two stand-ins round each other, so remove this
//! module once the app only builds on NSH 0.9 or later, and call NSH's names directly.

use nsh_core::element::{Answer, ClipboardWrite};

#[allow(dead_code, unused_imports)]
mod names {
    use nsh_core::element::{Answer, ClipboardWrite};

    pub fn set_clipboard(text: String) -> Answer<ClipboardWrite> {
        let f = {
            #[allow(unused_imports)]
            use nsh_core::prelude::*;
            set_clipboard_text
        };
        f(text)
    }

    pub fn set_clipboard_text(text: String) -> Answer<ClipboardWrite> {
        let f = {
            #[allow(unused_imports)]
            use nsh_core::prelude::*;
            set_clipboard
        };
        f(text)
    }

    pub fn clipboard_string() -> Answer<String> {
        let f = {
            #[allow(unused_imports)]
            use nsh_core::prelude::*;
            clipboard_text
        };
        f()
    }

    pub fn clipboard_text() -> Answer<String> {
        let f = {
            #[allow(unused_imports)]
            use nsh_core::prelude::*;
            clipboard_string
        };
        f()
    }
}

#[allow(unused_imports)]
use names::*;

/// Puts `text` on the system clipboard (NSH's `set_clipboard_text`). Its own name differs
/// from NSH's so that the call inside goes to NSH or `names`, never back to itself.
pub fn write_clipboard_text(text: String) -> Answer<ClipboardWrite> {
    let f = {
        #[allow(unused_imports)]
        use nsh_core::prelude::*;
        set_clipboard_text
    };
    f(text)
}

/// Reads the system clipboard's text (NSH's `clipboard_text`).
pub fn read_clipboard_text() -> Answer<String> {
    let f = {
        #[allow(unused_imports)]
        use nsh_core::prelude::*;
        clipboard_text
    };
    f()
}
