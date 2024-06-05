extern crate json;

pub struct Food {
    name: String,
    calories: [String; 2],
    proteins: f32,
    fats: f32,
    carbs: f32,
    nbr_of_portions: f32,
}

pub fn calculate_macros(foods: Vec<Food>) -> json::JsonValue {
    let mut cals: f32 = 0.0; 
    let mut carbs: f32 = 0.0; 
    let mut proteins: f32 = 0.0; 
    let mut fats: f32 = 0.0;

    for food in foods {
        let portions = food.nbr_of_portions;
        cals += parse_calories(&food.calories) * portions;
        carbs += food.carbs * portions;
        proteins += food.proteins * portions;
        fats += food.fats * portions
    }

    json::object! {
        "cals": (cals * 100.0).round() / 100.0,
        "carbs": (carbs * 100.0).round() / 100.0,
        "proteins": (proteins * 100.0).round() / 100.0,
        "fats": (fats * 100.0).round() / 100.0
    }
}

pub fn parse_calories(calories: &[String; 2]) -> f32 {
    let kcal_string = &calories[1];
    let kcal_value: f32 = kcal_string
    .replace("kcal", "")
    .trim()
    .parse()
    .unwrap_or(0.0);
    kcal_value
}