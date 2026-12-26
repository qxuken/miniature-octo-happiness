#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn retained_trace_removal_advances_once_and_invalidates_the_handle() {
        assert_eq!(
            fixed(3).err().map(|e| e.to_string()).as_deref(),
            Some("unsupported trace version")
        );
        let trace = Trace {
            version: 2,
            cells: vec![
                [8, 0, 0, 0],
                [10, 0, 0, 0],
                [9, 0, 0, 0],
                [11, 0, 1, 0],
                [9, 0, 0, 0],
                [12, 0, 0, 0],
                [13, 0, 1, 0],
                [11, 0, 1, 0],
                [13, 0, 1, 0],
            ],
        };
        let result = trace.expected();
        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            concat!(
                "0 8 0 1 [] H=1[] R=- X=-\n",
                "1 10 0 2 [] H=1[] R=1 X=1\n",
                "2 9 0 2 [] H=- R=1 X=-\n",
                "3 11 0 2 [] H=1[] R=1 X=-\n",
                "4 9 0 2 [] H=- R=1 X=-\n",
                "5 12 0 2 [] H=- R=1 X=-\n",
                "6 13 0 3 [] H=- R=- X=-\n",
                "7 11 3 3 [] H=- R=- X=-\n",
                "8 13 3 3 [] H=- R=- X=-\n",
            )
        );
    }
}
