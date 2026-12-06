use studyfrog_md::blocks::{Block, Span};

pub fn paragraph(blocks: &[Block], i: usize) -> &[Span] {
    match &blocks[i] {
        Block::Paragraph(s) | Block::Heading { spans: s, .. } => s,
        other => panic!("not text: {other:?}"),
    }
}
