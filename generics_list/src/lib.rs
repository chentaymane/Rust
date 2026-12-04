#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self {
            head : None
        }
    }

    pub fn push(&mut self, value: T) {
        let node = Node {
            value : value ,
            next : match self.head.take() {
                Some(old) => Some(Box::new(old)) ,
                None => None
            }
        } ;
        self.head = Some(node) ;
    }

    pub fn pop(&mut self) {
        match self.head.take() {
            Some(node) => {
                self.head = match node.next {
                    Some(boxed) => Some(*boxed) ,
                    None => None
                } ;
            } ,
            None => {}
        }
    }

    pub fn len(&self) -> usize {
        match &self.head {
            Some(node) => {
                let mut count = 1 ;
                let mut current = &node.next ;
                while let Some(n) = current {
                    count += 1 ;
                    current = &n.next ;
                }
                count
            } ,
            None => 0
        }
    }
}