use std::time::SystemTime;

pub struct Block{
    timestamp: u128,
    transactions: String,
    prev_block_hash: String,
    hash: String,
    nonce: i32,
    height: i32,
}

pub struct Blockchain{
    blocks: Vec<Block>,

}

impl Block{
    pub fn new_block(data: String, prev_block_hash: String, height: usize) -> Result<Block> {
        let timestamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_millis();
        let block Block{
            timestamp,
            transactions: data,
            prev_block_hash,
            hash: String::new(),
            nonce: 0,
            height: height as i32,
        }
        Ok(block)
    }
}