pub trait VecExtensions<T> {
    fn get_rand(&self) -> Option<&T>;

    fn draw(&mut self) -> Option<T>;

    fn pull(&mut self, amount: usize) -> Vec<T>;

    fn append(&self, other: &Self) -> Vec<T>;

    fn prepend(&self, other: &Self) -> Vec<T>;

    fn last(&self) -> Option<&T>;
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

    fn pull(&mut self, amount: usize) -> Vec<T> {
        let mut result = vec![];
        for _ in 0..amount {
            match self.draw() {
                Some(x) => result.push(x),
                None => ()
            }
        }

        result
    }

    fn append(&self, other: &Self) -> Vec<T> {
        vec![self.clone(), other.clone()].concat()
    }

    fn prepend(&self, other: &Self) -> Vec<T> {
        vec![other.clone(), self.clone()].concat()
    }

    fn last(&self) -> Option<&T> {
        let len = self.len();

        match len {
            0 => None,
            x => self.iter().nth(x)
        }
    }
}
