pub trait VecExtensions<T> {
    fn get_rand(&self) -> Option<&T>;

    fn draw(&mut self) -> Option<T>;

    fn pull(&mut self, amount: usize) -> Self;

    fn append(&self, other: &Self) -> Self;

    fn prepend(&self, other: &Self) -> Self;
}

impl<T: Clone> VecExtensions<T> for Vec<T> {
    fn get_rand(&self) -> Option<&T> {
        match self.len() {
            0 => None,
            _ => self.iter().nth(rand::random_range(0..self.len()))
        }
    }

    fn draw(&mut self) -> Option<T> {
        match self.len() {
            0 => None,
            _ => Some(self.remove(rand::random_range(0..self.len())))
        }
    }

    fn pull(&mut self, amount: usize) -> Self {
        let mut result = vec![];
        for _ in 0..amount {
            match self.draw() {
                Some(x) => result.push(x),
                None => ()
            }
        }

        result
    }

    fn append(&self, other: &Self) -> Self {
        vec![self.clone(), other.clone()].concat()
    }

    fn prepend(&self, other: &Self) -> Self {
        vec![other.clone(), self.clone()].concat()
    }
}
