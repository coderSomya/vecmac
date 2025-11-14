macro_rules! svec{
    //empty case
    () => {
        Vec::new()
    };
    //single element case
    ($element: expr)=>{{
        let mut v = Vec::new();
        v.push($element);
        v
    }};
    // element, count syntax
    ($element:expr; $count:expr) => {{
        let mut vs = Vec::new();
        vs.resize($count, $element);
        vs
    }};
    //multiple elements
    ($($element:expr),+)=> {{
        let mut vs = Vec::new();
        $(vs.push($element);)+
        vs
    }};
}

#[test]
fn test_empty(){
    let v: Vec<u32> = svec![];
    assert!(v.is_empty())
}

#[test]
fn test_single(){
    let v: Vec<u32> = svec![13];
    assert!(!v.is_empty());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0], 13);
}

#[test]
fn test_element_count(){
    let v: Vec<u32> = svec![4; 9];
    assert_eq!(v.len(), 9);
    assert_eq!(v[0], 4);
    assert_eq!(v[1], 4);
}

#[test]
fn test_multiple_element(){
    let v: Vec<u32> = svec![13, 42, 37];
    assert_eq!(v.len(), 3);
    assert_eq!(v[0], 13);
}