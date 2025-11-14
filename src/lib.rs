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

