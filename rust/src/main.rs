use std::io::{Read, Write};
use wx_encoding::*;
fn main() {
    let mut inp = Vec::new();
    std::io::stdin().read_to_end(&mut inp).unwrap();
    let mut p = 0;
    let mut w = std::io::BufWriter::new(std::io::stdout());
    while p < inp.len() {
        let n = u32::from_le_bytes(inp[p..p + 4].try_into().unwrap()) as usize;
        let s = &inp[p + 4..p + 4 + n];
        p += 4 + n;
        let mut u = unuri(s);
        if let Some(z) = u.iter().position(|&b| b == 0) { u.truncate(z) }
        for r in [json(s), xml(s, true, false), xml(s, true, true), xml(s, false, false), xml(s, false, true), uri(s), u] {
            w.write_all(&(r.len() as u32).to_le_bytes()).unwrap();
            w.write_all(&r).unwrap();
        }
    }
}
