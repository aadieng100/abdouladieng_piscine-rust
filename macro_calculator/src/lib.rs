use json::object;
pub struct Food {
    pub name: String,
    pub calories: [String; 2],
    pub proteins: f64,
    pub fats: f64,
    pub carbs: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: Vec<Food>) -> json::JsonValue {
    let mut cals: f64 = 0.0;
    let mut carbs: f64 = 0.0;
    let mut proteins: f64 = 0.0;
    let mut fats: f64 = 0.0;

    for food in foods {
        let portions = food.nbr_of_portions;
        cals += parse_calories(&food.calories) * portions;
        carbs += food.carbs * portions;
        proteins += food.proteins * portions;
        fats += food.fats * portions
    }

    object! {
        "cals":conv(cals),
        "carbs": conv(carbs),
        "proteins": conv(proteins),
        "fats": conv(fats)
    }
}

fn conv(cals: f64) -> f64 {
    let c = (cals * 100.0).round() / 100.0;
    c
}

pub fn parse_calories(calories: &[String; 2]) -> f64 {
    let kcal_string = &calories[1];
    let kcal_value: f64 = kcal_string
        .replace("kcal", "")
        .trim()
        .parse()
        .unwrap_or(0.0);
    kcal_value
}
