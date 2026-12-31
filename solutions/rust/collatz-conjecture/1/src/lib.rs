pub fn collatz(n: u64) -> Option<u64> {
    if n <= 0 {
        None
    } else {
        let mut steps: u64 = 0;
        let mut start: u64 = n;

        while start > 1 {
            if start == 1 {
                break;
            }

            if start % 2 == 0 {
                start = start / 2;
            } else {
                start = (start * 3) + 1;
            }

            steps += 1;
        }
        
        Some(steps)
    }
}