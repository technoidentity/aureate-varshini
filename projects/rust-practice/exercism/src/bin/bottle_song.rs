pub fn recite(start_bottles: u32, take_down: u32) -> String{
    let numbers = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    let mut result = String::new();
    for i in 0..take_down {
        let current = start_bottles - i;
        let remaining = current - 1;

        let current_word = numbers[current as usize];
        let remaining_word = numbers[remaining as usize];

        let capitalized = format! (
            "{}{}", current_word[..1].to_uppercase(), &current_word[1..]
        );

        let current_bottle = if current == 1 {
            "bottle"
        } else {
            "bottles"
        };

        let remaining_bottle = if remaining == 1 {
            "bottle"
        } else {
            "bottles"
        };

        let verse = format! (
            "{capitalized} green {current_bottle} hanging on the wall,
            {capitalized} green {current_bottle} hanging on the wall,
            And if one green bottle should accidentally fall,
            There'll be {remaining_word} green {remaining_bottle} hanging on the wall."
        );

        result.push_str(&verse);

        if i < take_down - 1 {
            result.push_str("\n\n");
        }
    }
    result
}

fn main() {
    let song = recite(10, 10);
    println!("{song}");
}