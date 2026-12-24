/// Flat canonical VP8L Huffman lookup table `(rev_code, bit_len, symbol)` paired with its maximum bit length.
pub(crate) type Vp8lHuffmanTable = (Vec<(u16, u8, u16)>, u8);
