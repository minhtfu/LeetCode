// Structs are well defined and has a computable size at compile time
// Box allows for recursive structure
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>,
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode { next: None, val }
  }
}

struct Solution;

impl Solution {
  pub fn add_two_numbers(mut l1: Option<Box<ListNode>>, mut l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut dummy_head = ListNode::new(0);
    let mut current = &mut dummy_head;
    let mut carry = 0;

    while l1.is_some() || l2.is_some() || carry != 0 {
      // l1 is Option<Box<ListNode>>
      // &l1 is &Option<Box<ListNode>>
      // l1.is_ref() is Option<&Box<ListNode>>
      // We use is_ref to get the reference to the node inside without taking ownership
      // and allow us to use map_or, mapping 0 to None
      let v1 = l1.as_ref().map_or(0, |node| node.val);
      let v2 = l2.as_ref().map_or(0, |node| node.val);

      let sum = v1 + v2 + carry;
      carry = sum / 10;

      // Box::new(...) = "just a node in a box"
      // Some(...) = "there is something here" instead of None
      // Some(Box::new(...)) = "there is a next node, and it is this boxed node"
      current.next = Some(Box::new(ListNode::new(sum % 10)));

      // unwrap(): returns value if Some(value) from Option<T> otherwise crashes
      // Returns value if Ok(value) from Result<T,E> otherwise crashes
      // as opposed to using ? which would just return None instead of crashing
      // as_mut() turns a &mut Option<T> into a Option<&mut T>
      // We unwrap() and get &mut T if it exists
      current = current.next.as_mut().unwrap();

      l1 = l1.and_then(|node| node.next);
      l2 = l2.and_then(|node| node.next);
    }

    dummy_head.next
  }
}

fn main() {}
