
#[cfg(test)]
mod tests;


/// Less efficient but the grid can be used to trace the edits to convert word1 to word2
pub fn lev_distance(word1: &str, word2: &str) -> usize {
    let w1: Vec<char> = word1.chars().collect();
    let w2: Vec<char> = word2.chars().collect();

    let rows = w2.len() + 1;
    let cols = w1.len() + 1;

    let mut grid = vec![vec![0; cols]; rows];

    // Initialize first row
    for j in 0..cols {
        grid[0][j] = j;
    }

    // Initialize first column
    for i in 0..rows {
        grid[i][0] = i;
    }

    for i in 1..rows {
        for j in 1..cols {
            let cost = if w1[j - 1] == w2[i - 1] { 0 } else { 1 };

            grid[i][j] = (grid[i - 1][j] + 1)
                .min(grid[i][j - 1] + 1)
                .min(grid[i - 1][j - 1] + cost);
        }
    }

    grid[w2.len()][w1.len()]
}




//------------------------------
// A more efficient version
//------------------------------




pub fn levenshtein(a: &str, b: &str) -> usize {
    let b_len = b.chars().count();

    let mut cache: Vec<usize> = (1..b_len + 1).collect();

    let mut result = b_len;

    for (i, a_elem) in a.chars().enumerate() {
        result = i + 1;
        let mut distance_b = i;

        for (j, b_elem) in b.chars().enumerate() {
            let cost = usize::from(a_elem != b_elem);
            let distance_a = distance_b + cost;
            distance_b = cache[j];
            result = std::cmp::min(result + 1, std::cmp::min(distance_a, distance_b + 1));
            cache[j] = result;
        }
    }

    result
}







//------------------------------
// Bite-wise ASCII only version
//------------------------------






/// Fast ASCII-only Levenshtein distance using Myers bit-parallel algorithm
/// 
/// Must be used when you are sure the input is ASCII that is less than 64 characters in length
#[inline(always)]
pub unsafe fn levenshtein_ascii_unsafe(a: &str, b: &str) -> usize {
    // Ensure pattern is the shorter string
    if a.len() > b.len() {
        return unsafe {levenshtein_ascii_unsafe(b, a)};
    }

    let a = a.as_bytes();
    let b = b.as_bytes();

    let m = a.len();
    let n = b.len();

    if m == 0 {
        return n;
    }
    if m > 64 {
        panic!("Pattern length > 64 not supported");
    }

    unsafe {
        myers_64(a, b, m, n)
    }
}

#[inline(always)]
unsafe fn myers_64(a: &[u8], b: &[u8], m: usize, n: usize) -> usize {
    let mut peq = [0u64; 256];

    // Build equality bitmasks
    for i in 0..m {
        let c = unsafe { *a.get_unchecked(i) };
        peq[c as usize] |= 1u64 << i;
    }

    let mut pv: u64 = !0;
    let mut mv: u64 = 0;
    let mut score = m as i64;
    let high_bit = 1u64 << (m - 1);

    for j in 0..n {
        let c = unsafe { *b.get_unchecked(j) };
        let eq = peq[c as usize];

        let xv = eq | mv;
        let xh = (((eq & pv).wrapping_add(pv)) ^ pv) | eq;

        let ph = mv | !(xh | pv);
        let mh = pv & xh;

        if (ph & high_bit) != 0 {
            score += 1;
        }
        if (mh & high_bit) != 0 {
            score -= 1;
        }

        pv = mh | !(xv | ph);
        mv = ph & xv;
    }

    score as usize
}
