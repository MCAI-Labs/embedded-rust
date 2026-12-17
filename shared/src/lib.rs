#![no_std]

/// 每行独立分批。批量为零或总次数溢出时返回 None。
pub fn writes(width: u32, height: u32, batch: u32) -> Option<u32> {
    if batch == 0 {
        return None;
    }
    width.div_ceil(batch).checked_mul(height)
}

#[cfg(test)]
mod tests {
    use super::writes;

    #[test]
    fn compares_buffers() {
        assert_eq!(writes(64, 8, 32), Some(16));
        assert_eq!(writes(64, 8, 8), Some(64));
    }

    #[test]
    fn ends_each_row_separately() {
        assert_eq!(writes(65, 8, 32), Some(24));
        assert_eq!(writes(4, 2, 32), Some(2));
    }

    #[test]
    fn handles_empty_invalid_and_overflow() {
        assert_eq!(writes(0, 8, 32), Some(0));
        assert_eq!(writes(1, 0, 32), Some(0));
        assert_eq!(writes(1, 1, 0), None);
        assert_eq!(writes(u32::MAX, 2, 1), None);
    }
}
