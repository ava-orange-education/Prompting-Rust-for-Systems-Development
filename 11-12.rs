use rayon::prelude::*;

let result: Vec<_> = data.par_iter()
    .filter(|x| x.is_valid())
    .map(|x| x.transform())
    .collect();
