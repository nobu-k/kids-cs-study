/** Animations for the topics about SQL. */
import type { Animation } from "./scene.js";
import { scanStory, tableStory } from "./table_stories.js";

const BOOKS = ["Emma novel 1815 474", "Kokoro novel 1914 248", "Frankenstein sci-fi 1818 280", "War~and~Peace novel 1869 1225", "The~Time~Machine sci-fi 1895 118"];
const BOOK = "book: title genre year pages";

export const sqlAnimations: Record<string, Animation> = {
  "sql/select_columns": scanStory("SELECT title, year FROM book", BOOK, BOOKS, "result: title year", ([title = "", , year = ""]) => [title.replaceAll(" ", "~") + " " + year, "Copy the two columns of this row."], "All rows, but only the columns that you asked for."),
  "sql/choose_rows": scanStory(
    "SELECT title, pages … WHERE pages > 500",
    BOOK,
    BOOKS,
    "result: title pages",
    ([title = "", , , pages = ""]) => (Number(pages) > 500 ? [title.replaceAll(" ", "~") + " " + pages, pages + " > 500 is true: keep the row."] : [null, pages + " > 500 is false."]),
    "Only the rows whose condition is true.",
  ),
  "sql/two_conditions": scanStory(
    "genre = 'sci-fi' AND (year < 1850 OR pages < 150)",
    BOOK,
    BOOKS,
    "result: title",
    ([title = "", genre = "", year = "", pages = ""]) => {
      if (genre !== "sci-fi") {
        return [null, "The genre is wrong. The rest does not matter anymore."];
      }
      return Number(year) < 1850 || Number(pages) < 150 ? [title.replaceAll(" ", "~"), "The genre is right, and " + (Number(year) < 1850 ? "the book is old." : "the book is short.")] : [null, "Neither old nor short."];
    },
    "One of the two conditions in the brackets is enough.",
  ),
  "sql/search_title": scanStory(
    "title LIKE 'The %'",
    "book: title",
    ["Emma", "The~Time~Machine", "Theology~for~Cats", "The~End", "In~The~Dark"],
    "result: title",
    ([title = ""]) =>
      title.startsWith("The ") ? [title.replaceAll(" ", "~"), "\"The \" fits, and % stands for \"" + title.slice(4) + "\"."] : [null, title.startsWith("The") ? "After \"The\", there should be a space." : "The text must begin with \"The \"."],
    "Two titles fit the pattern.",
  ),
  "sql/longest_books": tableStory(
    "ORDER BY pages DESC LIMIT 3",
    ["The rows have no special order.", "book: title pages; . Emma 474; . Kokoro 248; . Anna~Karenina 864; . War~and~Peace 1225; . Botchan 184"],
    ["ORDER BY pages DESC: sort by the pages, the greatest number first.", "book: title pages; f War~and~Peace 1225; f Anna~Karenina 864; f Emma 474; f Kokoro 248; f Botchan 184"],
    ["LIMIT 3: the others are not needed.", "book: title pages; d War~and~Peace 1225; d Anna~Karenina 864; d Emma 474; m Kokoro 248; m Botchan 184"],
    ["The three longest books.", "book: title pages; d War~and~Peace 1225; d Anna~Karenina 864; d Emma 474"],
  ),
  "sql/not_returned": scanStory(
    "WHERE returned IS NULL",
    "loan: book returned",
    ["5 2024-01-20", "1 2024-02-11", "1 NULL", "7 2024-04-02", "5 NULL"],
    "result: book",
    ([book = "", returned]) => (returned === "NULL" ? [book, "NULL IS NULL is true. (NULL = NULL would not be true!)"] : [null, "There is a date, so the book is back."]),
    "Two books are still with somebody.",
  ),
  "sql/countries": scanStory(
    "SELECT DISTINCT country FROM author",
    "author: name country",
    ["Austen England", "Verne France", "Shelley England", "Wells England", "Soseki Japan"],
    "result: country",
    ([name, country = ""]) => (name === "Shelley" || name === "Wells" ? [null, country + " is in the result already."] : [country, country + " is new."]),
    "Each country once.",
  ),
  "sql/reading_time": scanStory(
    "SELECT title, ROUND(pages / 40.0, 1) AS hours",
    BOOK,
    BOOKS,
    "result: title hours",
    ([title = "", , , pages = ""]) => [title.replaceAll(" ", "~") + " " + (Math.round(Number(pages) / 4) / 10).toFixed(1), pages + " / 40.0 = " + Number(pages) / 40],
    "The column hours exists only in the result.",
  ),
  "sql/short_or_long": scanStory(
    "CASE WHEN pages < 200 … WHEN pages < 600 … ELSE … END",
    BOOK,
    BOOKS,
    "result: title length",
    ([title = "", , , pages = ""]) => {
      const [length, text] = Number(pages) < 200 ? ["short", "The first condition is true: " + pages + " < 200."] : Number(pages) < 600 ? ["medium", pages + " < 200 is false, but " + pages + " < 600 is true."] : ["long", "No condition is true, so ELSE is used."];
      return [title.replaceAll(" ", "~") + " " + length, text];
    },
    "Each row has got one of three values.",
  ),
  "sql/book_numbers": tableStory(
    "SELECT COUNT(*), MIN(year), AVG(pages)",
    ["Many rows become a single one.", "book: title year pages; . Emma 1815 474; . Botchan 1906 184; . Beowulf NULL 120", "result: COUNT(*) MIN(year) AVG(pages)"],
    ["COUNT(*) counts the rows.", "book: title year pages; f Emma 1815 474; f Botchan 1906 184; f Beowulf NULL 120", "result: COUNT(*) MIN(year) AVG(pages); f 3"],
    ["MIN(year) ignores NULL: 1815 is the smallest year.", "book: title year pages; f Emma 1815 474; . Botchan 1906 184; m Beowulf NULL 120", "result: COUNT(*) MIN(year) AVG(pages); f 3 1815"],
    ["AVG(pages): (474 + 184 + 120) / 3 = 259.3", "book: title year pages; f Emma 1815 474; f Botchan 1906 184; f Beowulf NULL 120", "result: COUNT(*) MIN(year) AVG(pages); d 3 1815 259.3"],
  ),
  "sql/books_per_genre": tableStory(
    "SELECT genre, COUNT(*) … GROUP BY genre",
    ["Five books.", "book: title genre; . Emma novel; . Frankenstein sci-fi; . Kokoro novel; . Beowulf poem; . Botchan novel", "result: genre COUNT(*)"],
    ["GROUP BY genre: rows with the same genre come together.", "book: title genre; f Emma novel; f Kokoro novel; f Botchan novel; c Frankenstein sci-fi; d Beowulf poem", "result: genre COUNT(*)"],
    ["Three rows are novels.", "book: title genre; f Emma novel; f Kokoro novel; f Botchan novel; m Frankenstein sci-fi; m Beowulf poem", "result: genre COUNT(*); f novel 3"],
    ["One row for each group.", "book: title genre; f Emma novel; f Kokoro novel; f Botchan novel; c Frankenstein sci-fi; d Beowulf poem", "result: genre COUNT(*); f novel 3; c sci-fi 1; d poem 1"],
  ),
  "sql/busy_readers": tableStory(
    "GROUP BY member_id HAVING COUNT(*) >= 3",
    ["Who has borrowed which book?", "loan: book member; . 5 Ana; . 6 Ben; . 1 Ana; . 6 Dora; . 3 Ben; . 6 Ana; . 7 Ben", "groups: member COUNT(*)"],
    ["First, make groups and count.", "loan: book member; f 5 Ana; f 1 Ana; f 6 Ana; c 6 Ben; c 3 Ben; c 7 Ben; . 6 Dora", "groups: member COUNT(*); f Ana 3; c Ben 3; . Dora 1"],
    ["Then HAVING looks at each group: is the number at least 3?", "loan: book member; m 5 Ana; m 1 Ana; m 6 Ana; m 6 Ben; m 3 Ben; m 7 Ben; m 6 Dora", "groups: member COUNT(*); d Ana 3; d Ben 3; w Dora 1"],
    ["WHERE could not do this: it works before there are any groups.", "loan: book member; m 5 Ana; m 1 Ana; m 6 Ana; m 6 Ben; m 3 Ben; m 7 Ben; m 6 Dora", "groups: member COUNT(*); d Ana 3; d Ben 3"],
  ),
};
