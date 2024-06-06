extern crate case;

pub use case::CaseExt;

pub fn edit_distance(source: &str, target: &str) -> usize {
    let source_len = source.len();
    let target_len = target.len();

    let mut dp = vec![vec![0; target_len + 1]; source_len + 1];

    for i in 0..=source_len {
        dp[i][0] = i;
    }
    for j in 0..=target_len {
        dp[0][j] = j;
    }

    for i in 1..=source_len {
        for j in 1..=target_len {
            let cost = if source.chars().nth(i - 1) == target.chars().nth(j - 1) {
                0
            } else {
                1
            };

            dp[i][j] = *[
                dp[i - 1][j] + 1,      
                dp[i][j - 1] + 1,       
                dp[i - 1][j - 1] + cost,
            ]
            .iter()
            .min()
            .unwrap();
        }
    }

    dp[source_len][target_len]
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if !has_good_case(compared) && !has_good_case(expected) {
        return None;
    }

    let compared_lower = compared.to_lowercase();
    let expected_lower = expected.to_lowercase();

    let distance = edit_distance(&compared_lower, &expected_lower);
    let expected_len = expected.len();

    let similarity = 100.0 * (expected_len as f64 - distance as f64) / expected_len as f64;

    if similarity > 50.0 {
        Some(format!("{:.0}%", similarity))
    } else {
        None
    }
}

fn has_good_case(s: &str) -> bool {
    !s.contains(' ') && !s.contains('-')
}
