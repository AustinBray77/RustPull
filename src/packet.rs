pub struct TCPPacket {
    source: u16,
    dest: u16,
    seq_num: u32,
    header_len: u8,
    checksum: u8,
}

const LEN_MASK: u8 = 0b11110000;
const SYN_FLAG: u8 = 0b00000010;
const ACK_FLAG: u8 = 0b00010000;

impl TCPPacket {
    pub fn new(source: u16, dest: u16) -> Self {
        Self {
            source: source,
            dest: dest,
            seq_num: 0,
            header_len: 20,
            checksum: 0,
        }
    }

    pub fn load_consts(&self) -> [u8; 20] {
        let mut output: [u8; 20] = [0; 20];

        let source_bytes = self.source.to_le_bytes();

        (&mut output[0..2]).copy_from_slice(&source_bytes);

        let dest_bytes = self.dest.to_le_bytes();

        (&mut output[2..4]).copy_from_slice(&dest_bytes);

        let seq_num = self.seq_num.to_le_bytes();

        (&mut output[4..8]).copy_from_slice(&seq_num);

        output[13] = (self.header_len << 4) & LEN_MASK;

        output
    }

    pub fn syn_packet(&self) -> [u8; 20] {
        let mut output = self.load_consts();

        output[14] = SYN_FLAG;

        output
    }

    pub fn ack_packet(&self) -> [u8; 20] {
        let mut output = self.load_consts();

        output[14] = ACK_FLAG;

        output
    }
}
