use json::object;

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}
pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut cals =0.0 ;
    let mut carbs =0.0 ;
    let mut proteins =0.0 ;
    let mut fats =0.0 ;

    for f in foods {
        cals += f.calories.1.replace("kcal", "").parse::<f64>().unwrap()*f.nbr_of_portions;
        carbs +=f.carbs*f.nbr_of_portions;
        proteins +=f.proteins *f.nbr_of_portions;
        fats +=f.fats*f.nbr_of_portions ;
    }
    
    object! {
        cals : (cals*100.0).round()/100.0 ,
        carbs :(carbs *100.0).round()/100.0,
        proteins :(proteins *100.0).round()/100.0,
        fats :(fats*100.0).round()/100.0
    }
}

fn main() {
    let foods = [
        Food {
            name: "big mac".to_owned(),
            calories: ("2133.84kJ".to_owned(), "510kcal".to_owned()),
            proteins: 27.,
            fats: 26.,
            carbs: 41.,
            nbr_of_portions: 2.,
        },
        Food {
            name: "pizza margherita".to_owned(),
            calories: ("1500.59kJ".to_owned(), "358.65kcal".to_owned()),
            proteins: 13.89,
            fats: 11.21,
            carbs: 49.07,
            nbr_of_portions: 4.9,
        },
    ];

    println!("{:#}", calculate_macros(&foods));
}