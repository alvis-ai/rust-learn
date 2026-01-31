fn main() {
    let array = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let a = binary_search(array, 1);
    println!("{:?}", a);
}

/// 1. 二分查找算法
fn binary_search<E: PartialOrd>(data: Vec<E>, target: E) -> i32 {
    let mut left = 0;
    let mut right = (data.len() - 1) as i32;
    while left <= right {
        let middle = (left + right) / 2;
        if data[middle as usize] > target {
            right = middle - 1;
        }else if data[middle as usize] < target {
            left = middle + 1;
        }else {
            return middle;
        }
    }
    return -1;
}


/// 2. 移除元素
#[warn(dead_code)]
fn remove_target<E: PartialOrd + Copy>(data: &mut Vec<E>, target: E) -> i32 {
    let mut slow = 0;
    for fast in 0..data.len() {
        if data[fast] != target {
            data[slow] = data[fast];
            slow += 1;
        }
    }
    return slow as i32;
}

/// 3. LeetCode：977.有序数组的平方
fn sorted_array_pingfang(_array: Vec<i32>) -> Vec<i32>{
    let mut result:Vec<i32> = vec![];
    let mut i = 0;
    let mut j = _array.len() - 1;
    while i <= j { 
        if _array[i] * _array[i] > _array[j] * _array[j] {
            result.push(_array[i] * _array[i]);
            i += 1;
        } else {
            result.push(_array[j] * _array[j]);
            j -= 1;
        }
    }
    result
}

/// 4. LeetCode 209 长度最小的子数组
fn min_len_child_array(_array: Vec<i32>, s: i32) -> i32{
    let mut result = _array.len();
    let mut sum = 0;
    let mut i = 0;
    for j in 0.._array.len() {
        sum += _array[j];
        while sum > s {
            let subL = j - i + 1;
            result = if result > subL { subL } else { result };
            sum -= _array[i];
            i += 1;
        }
    }
    result as i32
}

#[derive(Debug)]
struct Node<T>{
    value: T,
    next: Option<Box<Node<T>>>
}

impl<T> Node<T> {
    fn new(value: T)-> Box<Node<T>> {
        Box::new(Node{value, next:None})
    }

    fn link(&mut self, node: Box<Node<T>>) {
        self.next = Some(node)
    }
}

#[derive(Debug)]
struct BoxedLinkList<T>{
    head: Option<Box<Node<T>>>
}

impl <T: PartialEq> BoxedLinkList<T> {
    fn new()->BoxedLinkList<T> {
        BoxedLinkList { head: None }
    }

    fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    fn push_front(&mut self, value: T) {
        let mut new_node = Node::new(value);
        if let Some(node) = self.head.take() {
            new_node.link(node);
        }
        self.head = Some(new_node);
    }

    fn pop_front(&mut self) -> Option<T> {
        match self.head.take() {
            None => None,
            Some(node) => {
                self.head = node.next;
                Some(node.value)
            }
        }
    }

    fn push_back(&mut self, value: T) {
        let new_node = Node::new(value);
        match self.head.as_mut() {
            None => self.head = Some(new_node),
            Some(mut curr) => {
                while curr.next.is_some() {
                    curr = curr.next.as_mut().unwrap();
                }
                curr.link(new_node);
            }
        }
    }

    fn pop_back(&mut self) -> Option<T> {
        match self.head.as_mut() {
            None => None,
            Some(mut curr) => {
                while curr.next.is_some() && curr.next.as_ref().unwrap().next.is_some() {
                    curr = curr.next.as_mut().unwrap();
                }
                match curr.next {
                    Some(_) => {
                        Some(curr.next.take().unwrap().value)
                    }
                    None => Some(self.head.take().unwrap().value)
                }
            }
        }
    }

    fn remove(&mut self, value: T) {
        match self.head.as_mut() {
            None => (),
            Some(mut curr) => {
                while curr.next.is_none() && curr.next.as_ref().unwrap().next.is_some() { 
                    if curr.next.as_ref().unwrap().value == value {
                        //curr.next
                    } 
                    curr = curr.next.as_mut().unwrap();
                }
            }
        }  
    }


}

/// LeetCode：203.移除链表元素
fn remove_linklist_item() {
    
}
