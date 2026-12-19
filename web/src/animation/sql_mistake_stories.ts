/** Animations for the topic about queries that are wrong without an error. */
import type { Animation } from "./scene.js";
import { scanStory, tableStory } from "./table_stories.js";

export const sqlMistakeAnimations: Record<string, Animation> = {
  "sql_mistakes/null_equals": tableStory(
    "= NULL and IS NULL",
    ["Ana and Gil were invited by nobody.", "member: name invited_by; . Ana NULL; . Ben 1; . Gil NULL"],
    ["Is NULL = NULL? Nobody knows, so no row is kept.", "member: name invited_by; w Ana NULL; m Ben 1; w Gil NULL", "=~NULL: answer; w unknown; w unknown; w unknown"],
    ["IS NULL always answers with yes or no.", "member: name invited_by; d Ana NULL; m Ben 1; d Gil NULL", "=~NULL: answer; m unknown; m unknown; m unknown", "IS~NULL: answer; d yes; . no; d yes"],
  ),
  "sql_mistakes/lost_rows": tableStory(
    "ON or WHERE?",
    ["After the LEFT JOIN, Gil has a row with NULL.", "joined: name lent; . Ana 2024-01-08; . Ana 2024-03-05; . Gil NULL"],
    ["WHERE lent >= '2024-03-01' removes Gil: NULL is not larger.", "joined: name lent; m Ana 2024-01-08; d Ana 2024-03-05; w Gil NULL", "with~WHERE: name count; . Ana 1"],
    ["In ON, the condition only chooses the partners. Gil stays.", "joined: name lent; d Ana 2024-03-05; d Gil NULL", "with~WHERE: name count; m Ana 1", "with~ON: name count; d Ana 1; d Gil 0"],
  ),
  "sql_mistakes/counted_twice": tableStory(
    "One book, three rows",
    ["There is one book, and it was lent three times.", "book: id title; . 5 Frankenstein", "loan: id book; . 1 5; . 7 5; . 12 5"],
    ["The join makes three rows of it.", "book: id title; c 5 Frankenstein", "loan: id book; c 1 5; c 7 5; c 12 5", "joined: book.id loan.id; c 5 1; c 5 7; c 5 12"],
    ["COUNT(book.id) counts the same book three times.", "book: id title; . 5 Frankenstein", "loan: id book; . 1 5; . 7 5; . 12 5", "joined: book.id loan.id; w 5 1; w 5 7; w 5 12", "= COUNT(book.id) = 3"],
    ["COUNT(DISTINCT book.id) counts different numbers only.", "book: id title; d 5 Frankenstein", "loan: id book; . 1 5; . 7 5; . 12 5", "joined: book.id loan.id; d 5 1; m 5 7; m 5 12", "= COUNT(DISTINCT book.id) = 1"],
  ),
  "sql_mistakes/not_in_null": tableStory(
    "Is 7 not in the list?",
    ["Gil has the number 7. Is it not in the list?", "invited_by: value; . 1; . 2; . 4; . NULL"],
    ["It is not 1 ...", "invited_by: value; f 1; . 2; . 4; . NULL", "7~is~another~one: answer; d yes"],
    ["... and not 2, and not 4.", "invited_by: value; m 1; f 2; f 4; . NULL", "7~is~another~one: answer; d yes; d yes; d yes"],
    ["But the unknown value could be 7! The answer is unknown.", "invited_by: value; m 1; m 2; m 4; w NULL", "7~is~another~one: answer; d yes; d yes; d yes; w unknown"],
    ["Without NULL, the answer is clear.", "invited_by: value; d 1; d 2; d 4", "7~is~another~one: answer; d yes; d yes; d yes"],
  ),
  "sql_mistakes/whole_numbers": tableStory(
    "10 of 12",
    ["10 of 12 books are back.", "back: number; . 10", "all: number; . 12"],
    ["10 / 12 with whole numbers: the part after the point is lost.", "back: number; f 10", "all: number; f 12", "10~/~12: number; w 0"],
    ["0 * 100 is still 0.", "back: number; . 10", "all: number; . 12", "10~/~12: number; w 0", "*~100: number; w 0"],
    ["First 100.0 * 10, and then the division.", "back: number; . 10", "all: number; . 12", "100.0~*~10: number; f 1000.0", "/~12: number; d 83.33"],
  ),
  "sql_mistakes/last_day": scanStory(
    "BETWEEN '2024-03-01' AND '2024-03-31'",
    "entrance: time",
    ["2024-03-01~09:10", "2024-03-30~10:20", "2024-03-31~10:05", "2024-04-01~09:00"],
    "found: time",
    ([time = ""]) => {
      if (time <= "2024-03-31") {
        return [time.replace(" ", "~"), "This is between the two texts."];
      }
      return [null, time.startsWith("2024-03-31") ? "With a time, the text is longer than '2024-03-31', so it comes after it!" : "This is April."];
    },
    "Somebody who came in March is missing.",
  ),
  "sql_mistakes/text_order": tableStory(
    "Sort texts, sort numbers",
    ["As texts: the first letter decides, and 9 is the largest.", "points: player points; w Ana '95'; w Emil '9'; w Dora '88'; w Ben '120'; w Cem '1005'"],
    ["CAST turns each text into a number.", "points: player points; . Ana '95'; . Emil '9'; . Dora '88'; . Ben '120'; . Cem '1005'", "CAST: number; f 95; f 9; f 88; f 120; f 1005"],
    ["Sorted by the numbers, Cem wins.", "points: player points; d Cem '1005'; d Ben '120'; d Ana '95'; d Dora '88'; d Emil '9'", "CAST: number; d 1005; d 120; d 95; d 88; d 9"],
  ),
};
