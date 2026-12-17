// 과제 03 — 'The Twelve Days of Christmas' 가사 출력하기
// 출처: 3.5 제어 흐름 > 정리
//
// 할 일
// - 노래의 반복 구조를 이용해 12절 가사를 출력한다.
//   각 절은 "On the <n번째> day of Christmas my true love sent to me"로 시작하고,
//   그날의 선물부터 첫째 날 선물까지 거꾸로 나열한다.
// - 가사를 통째로 println! 12번 쓰지 말고, 배열과 for 루프(.rev() 포함)로 만든다.
//
// 선물 목록(1~12일): a partridge in a pear tree, two turtle doves, three French hens,
// four calling birds, five golden rings, six geese a-laying, seven swans a-swimming,
// eight maids a-milking, nine ladies dancing, ten lords a-leaping,
// eleven pipers piping, twelve drummers drumming
//
// 더 해 보기
// - 둘째 날부터는 마지막 줄이 "And a partridge in a pear tree"가 되게 한다.

use 

fn main() {
    
    let first_lyrics: [&str; 2] = ["On the", "day of Christmas my true love sent to me"]
    let next_lyrics: [&str: 12] = ["a partridge in a pear tree", "turtle doves", "French hens", 
                                   "calling birds", "golden rings", "geese a-laying", "swans a-swimming", "maids a-milking", 
                                   "ladies dancing", "lords a-leaping", "pipers piping", "drummers drumming"];

    for i in (1..=12) {
        println!("On the",)
    }

    fn get_new_lyrics_by_nums(num : u8) {
        for i in (1..=num) {
            if(num == 12) {
                println!("{lyric}", next_lyrics[]);
                break;
            }

            if(i == 1) {
                println!("and {lyric}", next_lyrics[i - 1]);
            } else if{
                println!("{num} {lyric}\n", i, next_lyrics[i - 1]);
            }
        }
    }


}