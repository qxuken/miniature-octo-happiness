#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn edits_check_each_value_and_both_containers() {
        let commands = [
            [0, 0, 1],
            [0, 129, 2],
            [2, 129, 0],
            [6, 32, 0],
            [4, 32, 7],
            [5, 33, 0],
            [7, 32, 0],
            [1, 0, 0],
        ];
        let c = v::collect(|| value_ops(commands.as_flattened()));
        c.expect("Model::read(&map)", commands.len());
        c.expect("Model::read(&list)", commands.len());
        c.expect("Model::read(&value),expected", commands.len() * 2);
        c.expect("list.list_set(index,&value),Err", 1);
    }
}
