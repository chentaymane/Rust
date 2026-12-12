pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    if arr.len() <= 1 {
        return vec![];
    }

    let mut res = Vec::new();

    for i in 0..arr.len() {
        let mut p = 1;

        for j in 0..arr.len() {
            if i != j {
                p *= arr[j];
            }
        }

        res.push(p);
    }

    res
}