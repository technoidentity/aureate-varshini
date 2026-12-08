fn main() {
}

#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: Get a slice called `nice_slice` out of the array `a` so that the test passes.
<<<<<<< HEAD
        // let nice_slice = ???
=======
        let nice_slice = &a[1..4];
>>>>>>> 4300c9bdc1cf43ce4e47173f58b06cdb0c5e15a2

        assert_eq!([2, 3, 4], nice_slice);
    }
}
