pub fn edit_distance(source: &str, target: &str) -> usize {
    let source_len = source.len();
    let target_len = target.len();

    // Crée une matrice (tableau 2D) pour stocker les distances
    let mut dp = vec![vec![0; target_len + 1]; source_len + 1];

    // Initialise les distances de la première colonne et de la première ligne
    for i in 0..=source_len {
        dp[i][0] = i;
    }
    for j in 0..=target_len {
        dp[0][j] = j;
    }

    // Remplit la matrice en utilisant les distances minimales calculées
    for i in 1..=source_len {
        for j in 1..=target_len {
            let cost = if source.chars().nth(i - 1) == target.chars().nth(j - 1) {
                0
            } else {
                1
            };

            dp[i][j] = *[
                dp[i - 1][j] + 1,        // Suppression
                dp[i][j - 1] + 1,        // Insertion
                dp[i - 1][j - 1] + cost, // Substitution
            ]
            .iter()
            .min()
            .unwrap();
        }
    }

    // La distance d'édition est dans le coin inférieur droit de la matrice
    dp[source_len][target_len]
}
