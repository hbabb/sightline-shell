mod bar;
mod theme;

use crabshell::prelude::*;

fn main() {
    crabshell::run(|cx| cx.per_output(bar::build));
}
