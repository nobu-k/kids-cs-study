/** Animations for the topics about SQL with several tables, windows, and the design of a database. */
import type { Animation } from "./scene.js";
import { graphStory, story } from "./story.js";
import { joinStory, scanStory, tableStory } from "./table_stories.js";

const BOOKS = ["Emma 1", "Persuasion 1", "Kokoro 5", "Beowulf NULL"];
const AUTHORS = ["1 Austen", "2 Verne", "5 Soseki"];
const DAYS = ["Mon 12", "Tue 8", "Wed 15", "Thu 9"];

const byAuthor = (outer: boolean): Animation =>
  joinStory(
    outer ? "book LEFT JOIN author" : "book JOIN author",
    "book: title author_id",
    BOOKS,
    "author: id name",
    AUTHORS,
    (book, author) => book[1] === author[0],
    "result: title name",
    (book, author) => book[0] + " " + (author?.[1] ?? "NULL"),
    {
      pair: ([title = "", id = ""], count) => (count > 0 ? title + ": the author " + id + " fits." : outer ? title + " has no partner. It stays, with NULL." : title + " has no partner, so it is lost."),
      end: outer ? "All rows of the left table are in the result." : "Each book with its author. Beowulf is missing!",
      outer,
    },
  );

export const sqlJoinAnimations: Record<string, Animation> = {
  "sql_joins/books_and_authors": byAuthor(false),
  "sql_joins/all_books": byAuthor(true),
  "sql_joins/who_read_what": tableStory(
    "Three tables",
    ["The table loan stands between the two others.", "member: id name; . 1 Ana; . 2 Ben", "loan: member book; . 1 5; . 2 6; . 1 6", "book: id title; . 5 Frankenstein; . 6 Time~Machine"],
    ["The first loan connects Ana and Frankenstein.", "member: id name; f 1 Ana; . 2 Ben", "loan: member book; f 1 5; . 2 6; . 1 6", "book: id title; f 5 Frankenstein; . 6 Time~Machine", "result: name title; f Ana Frankenstein"],
    ["The second one connects Ben and The Time Machine.", "member: id name; . 1 Ana; f 2 Ben", "loan: member book; . 1 5; f 2 6; . 1 6", "book: id title; . 5 Frankenstein; f 6 Time~Machine", "result: name title; . Ana Frankenstein; f Ben Time~Machine"],
    ["One row for each loan.", "member: id name; f 1 Ana; . 2 Ben", "loan: member book; . 1 5; . 2 6; f 1 6", "book: id title; . 5 Frankenstein; f 6 Time~Machine", "result: name title; . Ana Frankenstein; . Ben Time~Machine; f Ana Time~Machine"],
  ),
  "sql_joins/never_lent": tableStory(
    "book LEFT JOIN loan … WHERE loan.id IS NULL",
    ["Who is missing in the table loan?", "book: id title; . 1 Emma; . 2 Persuasion; . 9 Kokoro", "loan: id book; . 3 1; . 10 1"],
    ["LEFT JOIN: Emma has two partners, the others have none.", "book: id title; c 1 Emma; . 2 Persuasion; . 9 Kokoro", "loan: id book; c 3 1; c 10 1", "joined: title loan.id; c Emma 3; c Emma 10; . Persuasion NULL; . Kokoro NULL"],
    ["Keep only the rows with NULL.", "book: id title; . 1 Emma; f 2 Persuasion; f 9 Kokoro", "loan: id book; . 3 1; . 10 1", "joined: title loan.id; w Emma 3; w Emma 10; d Persuasion NULL; d Kokoro NULL"],
  ),
  "sql_joins/count_loans": tableStory(
    "COUNT(*) or COUNT(loan.id)?",
    ["The members with their loans. Gil has none.", "joined: name loan.id; . Ana 1; . Ana 3; . Ben 2; . Gil NULL"],
    ["COUNT(*) counts the rows. Gil has a row, too!", "joined: name loan.id; f Ana 1; f Ana 3; c Ben 2; w Gil NULL", "COUNT(*): name count; . Ana 2; . Ben 1; w Gil 1"],
    ["COUNT(loan.id) does not count NULL.", "joined: name loan.id; f Ana 1; f Ana 3; c Ben 2; d Gil NULL", "COUNT(*): name count; m Ana 2; m Ben 1; m Gil 1", "COUNT(loan.id): name count; d Ana 2; d Ben 1; d Gil 0"],
  ),
  "sql_joins/invited": joinStory(
    "member AS guest JOIN member AS host",
    "guest: name invited_by",
    ["Ana NULL", "Ben 1", "Cem 1", "Dora 2"],
    "host: id name",
    ["1 Ana", "2 Ben", "3 Cem", "4 Dora"],
    (guest, host) => guest[1] === host[0],
    "result: guest host",
    (guest, host) => guest[0] + " " + (host?.[1] ?? ""),
    { pair: ([name = "", by = ""], count) => (count > 0 ? name + " was invited by the member " + by + "." : "Nobody has invited " + name + "."), end: "The same table twice, in two roles." },
  ),
  "sql_joins/above_average": tableStory(
    "WHERE pages > (SELECT AVG(pages) FROM book)",
    ["Which books are longer than the average?", "book: title pages; . Emma 474; . Kokoro 248; . Anna~Karenina 864; . Beowulf 120"],
    ["The query in the brackets comes first: (474 + 248 + 864 + 120) / 4.", "book: title pages; f Emma 474; f Kokoro 248; f Anna~Karenina 864; f Beowulf 120", "average: AVG(pages); f 426.5"],
    ["Then each row is compared with this number.", "book: title pages; d Emma 474; w Kokoro 248; d Anna~Karenina 864; w Beowulf 120", "average: AVG(pages); . 426.5", "result: title pages; d Emma 474; d Anna~Karenina 864"],
  ),
  "sql_joins/fans": scanStory(
    "WHERE id IN (1, 2, 4, 1)",
    "member: id name",
    ["1 Ana", "2 Ben", "3 Cem", "4 Dora"],
    "result: name",
    ([id = "", name = ""]) => ("124".includes(id) ? [name, id + " is in the list" + (id === "1" ? " twice, but Ana has only one row here." : ".")] : [null, id + " is not in the list."]),
    "IN asks a question about a row. It never repeats the row.",
  ),
  "sql_joins/favorites": tableStory(
    "WITH counts AS (…)",
    ["First step: count the loans of each book.", "loan: book; . 5; . 6; . 1; . 6; . 5; . 7", "counts: book loans"],
    ["The result gets the name counts.", "loan: book; f 5; f 6; . 1; f 6; f 5; . 7", "counts: book loans; . 5 2; . 6 2; . 1 1; . 7 1"],
    ["Second step: the greatest number is 2.", "loan: book; m 5; m 6; m 1; m 6; m 5; m 7", "counts: book loans; f 5 2; f 6 2; . 1 1; . 7 1", "max: MAX(loans); f 2"],
    ["Two books have this number.", "loan: book; m 5; m 6; m 1; m 6; m 5; m 7", "counts: book loans; d 5 2; d 6 2; m 1 1; m 7 1", "max: MAX(loans); . 2", "result: title loans; d Frankenstein 2; d Time~Machine 2"],
  ),
  "sql_joins/all_names": tableStory(
    "UNION ALL",
    ["Two results with the same number of columns.", "first: name kind; f Austen author; f Verne author", "second: name kind; c Ben member; c Zoe member"],
    ["UNION ALL puts one below the other.", "first: name kind; m Austen author; m Verne author", "second: name kind; m Ben member; m Zoe member", "result: name kind; f Austen author; f Verne author; c Ben member; c Zoe member"],
    ["ORDER BY name sorts the whole list at the end.", "first: name kind; m Austen author; m Verne author", "second: name kind; m Ben member; m Zoe member", "result: name kind; f Austen author; c Ben member; f Verne author; c Zoe member"],
  ),
  "sql_joins/family_tree": graphStory(
    "Who is here because of Ana?",
    "Ana 200 0, Ben 100 80, Cem 300 80, Dora 100 160, Emil 30 240, Fay 170 240, Gil 400 0",
    ["Arrows show who has invited whom.", "Ana>Ben, Ana>Cem, Ben>Dora, Dora>Emil, Dora>Fay"],
    ["The first query: invited by Ana.", "Ana>Ben, Ana>Cem, Ben>Dora, Dora>Emil, Dora>Fay", "Ana:m Ben:f Cem:f", "Ana>Ben:f Ana>Cem:f"],
    ["The second query: invited by one of the new ones.", "Ana>Ben, Ana>Cem, Ben>Dora, Dora>Emil, Dora>Fay", "Ana:m Ben:d Cem:d Dora:f", "Ben>Dora:f"],
    ["Once more.", "Ana>Ben, Ana>Cem, Ben>Dora, Dora>Emil, Dora>Fay", "Ana:m Ben:d Cem:d Dora:d Emil:f Fay:f", "Dora>Emil:f Dora>Fay:f"],
    ["Nobody new: finished.", "Ana>Ben, Ana>Cem, Ben>Dora, Dora>Emil, Dora>Fay", "Ana:m Ben:d Cem:d Dora:d Emil:d Fay:d"],
  ),
  "sql_windows/share_of_all": tableStory(
    "SUM(number) OVER ()",
    ["GROUP BY would make one row out of four.", "visitor: day number; . Mon 12; . Tue 8; . Wed 15; . Thu 9"],
    ["With OVER (), each row sees all rows: 12 + 8 + 15 + 9 = 44.", "visitor: day number; f Mon 12; f Tue 8; f Wed 15; f Thu 9", "result: day number sum; f Mon 12 44; f Tue 8 44; f Wed 15 44; f Thu 9 44"],
    ["So each row can calculate its share.", "visitor: day number; . Mon 12; . Tue 8; . Wed 15; . Thu 9", "result: day number sum percent; d Mon 12 44 27; d Tue 8 44 18; d Wed 15 44 34; d Thu 9 44 20"],
  ),
  "sql_windows/book_ranks": tableStory(
    "RANK() OVER (ORDER BY points DESC)",
    ["Who is first?", "game: name points; . Ana 70; . Ben 90; . Cem 70; . Dora 50"],
    ["Sort by the points.", "game: name points; f Ben 90; f Ana 70; f Cem 70; f Dora 50"],
    ["Ana and Cem are equal, so both are second.", "game: name points rank; d Ben 90 1; c Ana 70 2; c Cem 70 2; . Dora 50"],
    ["Three players are better than Dora: rank 4.", "game: name points rank; d Ben 90 1; d Ana 70 2; d Cem 70 2; f Dora 50 4"],
  ),
  "sql_windows/longest_of_genre": tableStory(
    "PARTITION BY genre ORDER BY pages DESC",
    ["The books in any order.", "book: title genre pages; . Emma novel 474; . Frankenstein sci-fi 280; . War~and~Peace novel 1225; . Time~Machine sci-fi 118"],
    ["Each genre is a group of its own, and is sorted.", "book: title genre pages; f War~and~Peace novel 1225; f Emma novel 474; c Frankenstein sci-fi 280; c Time~Machine sci-fi 118"],
    ["The numbers begin with 1 in each group.", "book: title genre pages place; f War~and~Peace novel 1225 1; f Emma novel 474 2; c Frankenstein sci-fi 280 1; c Time~Machine sci-fi 118 2"],
    ["place = 1: the longest book of each genre, with its title.", "book: title genre pages place; d War~and~Peace novel 1225 1; m Emma novel 474 2; d Frankenstein sci-fi 280 1; m Time~Machine sci-fi 118 2"],
  ),
  "sql_windows/visitors_so_far": tableStory(
    "SUM(number) OVER (ORDER BY day)",
    ...DAYS.map((row, index): [string, string, string] => {
      const numbers = DAYS.slice(0, index + 1).map((other) => other.split(" ")[1] as string);
      const total = (end: number): number => DAYS.slice(0, end + 1).reduce((sum, other) => sum + Number(other.split(" ")[1]), 0);
      return [
        row.slice(0, 3) + " sees itself and the days before: " + numbers.join(" + ") + " = " + total(index),
        "visitor: day number" + DAYS.map((other, position) => "; " + (position === index ? "f" : position < index ? "c" : ".") + " " + other).join(""),
        "result: day so~far" + DAYS.slice(0, index + 1).map((other, position) => "; " + (position === index ? "f" : "d") + " " + other.slice(0, 3) + " " + total(position)).join(""),
      ];
    }),
  ),
  "sql_windows/change_of_day": tableStory(
    "number - LAG(number) OVER (ORDER BY day)",
    ["Monday has no row before it: NULL.", "visitor: day number LAG; f Mon 12 NULL; . Tue 8; . Wed 15; . Thu 9", "result: day change; f Mon NULL"],
    ["Tuesday looks at Monday: 8 - 12 = -4", "visitor: day number LAG; c Mon 12 NULL; f Tue 8 12; . Wed 15; . Thu 9", "result: day change; . Mon NULL; f Tue -4"],
    ["Wednesday looks at Tuesday: 15 - 8 = 7", "visitor: day number LAG; . Mon 12 NULL; c Tue 8 12; f Wed 15 8; . Thu 9", "result: day change; . Mon NULL; . Tue -4; f Wed 7"],
    ["Thursday looks at Wednesday: 9 - 15 = -6", "visitor: day number LAG; . Mon 12 NULL; . Tue 8 12; c Wed 15 8; f Thu 9 15", "result: day change; . Mon NULL; . Tue -4; . Wed 7; f Thu -6"],
  ),
  "sql_windows/smooth": tableStory(
    "A window of three rows",
    ["One row: 12 / 1 = 12", "visitor: day number; f Mon 12; . Tue 8; . Wed 15; . Thu 9; . Fri 20", "result: day average; f Mon 12"],
    ["Two rows: (12 + 8) / 2 = 10", "visitor: day number; f Mon 12; f Tue 8; . Wed 15; . Thu 9; . Fri 20", "result: day average; . Mon 12; f Tue 10"],
    ["Three rows: (12 + 8 + 15) / 3 = 11.7", "visitor: day number; f Mon 12; f Tue 8; f Wed 15; . Thu 9; . Fri 20", "result: day average; . Mon 12; . Tue 10; f Wed 11.7"],
    ["The window moves on. Monday leaves it.", "visitor: day number; m Mon 12; f Tue 8; f Wed 15; f Thu 9; . Fri 20", "result: day average; . Mon 12; . Tue 10; . Wed 11.7; f Thu 10.7"],
    ["And again.", "visitor: day number; m Mon 12; m Tue 8; f Wed 15; f Thu 9; f Fri 20", "result: day average; . Mon 12; . Tue 10; . Wed 11.7; . Thu 10.7; f Fri 14.7"],
  ),
  "sql_design/create_table": tableStory(
    "A table with rules",
    ["id identifies a row, and name must not be missing.", "room: id name seats"],
    ["A complete row is fine.", "room: id name seats; f 1 Reading~room 20"],
    ["The seats may be unknown.", "room: id name seats; . 1 Reading~room 20; f 2 Cellar NULL"],
    ["A room without a name is refused.", "room: id name seats; . 1 Reading~room 20; . 2 Cellar NULL; w 3 NULL 5"],
    ["So is a second room with the number 1.", "room: id name seats; c 1 Reading~room 20; . 2 Cellar NULL; w 1 Attic 8"],
  ),
  "sql_design/new_members": tableStory(
    "INSERT INTO member (name, joined) VALUES …",
    ["Two columns are named, the others are left out.", "member: id name town joined; . 6 Fay Porto 2024; . 7 Gil NULL 2024"],
    ["The id is the next free number. The town becomes NULL.", "member: id name town joined; . 6 Fay Porto 2024; . 7 Gil NULL 2024; f 8 Jo NULL 2025"],
  ),
  "sql_design/bring_back": tableStory(
    "UPDATE … WHERE …",
    ["Emil brings the book 8 back.", "loan: id book member returned; . 8 8 Emil NULL; . 10 1 Fay NULL; . 12 5 Fay NULL"],
    ["WHERE finds the row, and only there the value changes.", "loan: id book member returned; f 8 8 Emil 2024-03-09; . 10 1 Fay NULL; . 12 5 Fay NULL"],
    ["Without WHERE, all rows would change!", "loan: id book member returned; w 8 8 Emil 2024-03-09; w 10 1 Fay 2024-03-09; w 12 5 Fay 2024-03-09"],
  ),
  "sql_design/inactive_members": tableStory(
    "DELETE … WHERE id NOT IN (…)",
    ["Who has never borrowed a book?", "member: id name; . 5 Emil; . 6 Fay; . 7 Gil", "loan: member; . 5; . 6; . 6"],
    ["5 and 6 are in the list, 7 is not.", "member: id name; d 5 Emil; d 6 Fay; w 7 Gil", "loan: member; c 5; c 6; c 6"],
    ["The row is gone.", "member: id name; . 5 Emil; . 6 Fay", "loan: member; . 5; . 6; . 6"],
  ),
  "sql_design/count_visit": tableStory(
    "INSERT … ON CONFLICT DO UPDATE",
    ["The first visitor of the day: the day is new, so a row is inserted.", "visit: day number; . 03-31 25; f 04-01 1"],
    ["The second one: there is a conflict with the key, so the number grows.", "visit: day number; . 03-31 25; c 04-01 2"],
    ["The third one: the same.", "visit: day number; . 03-31 25; c 04-01 3"],
    ["The next day begins with a new row.", "visit: day number; . 03-31 25; . 04-01 3; f 04-02 1"],
  ),
  "sql_design/reservations": tableStory(
    "book_id REFERENCES book (id)",
    ["The reservation refers to the book 5, which exists.", "reservation: id book_id; f 1 5", "book: id title; . 1 Emma; f 5 Frankenstein"],
    ["There is no book 99: refused.", "reservation: id book_id; . 1 5; w 2 99", "book: id title; . 1 Emma; . 5 Frankenstein"],
    ["Somebody waits for the book 5, so it cannot be deleted.", "reservation: id book_id; c 1 5", "book: id title; . 1 Emma; w 5 Frankenstein"],
  ),
  "sql_design/ratings": tableStory(
    "Two rules",
    ["Each pair of book and member is allowed once.", "rating: book member stars; . 5 Ana 5; . 5 Dora 1; . 6 Ana 3"],
    ["A second rating of Ana for the book 5 is refused.", "rating: book member stars; c 5 Ana 5; . 5 Dora 1; . 6 Ana 3; w 5 Ana 4"],
    ["Six stars are refused, too.", "rating: book member stars; . 5 Ana 5; . 5 Dora 1; . 6 Ana 3; w 6 Dora 6"],
  ),
  "sql_design/one_place": tableStory(
    "Say everything once",
    ["The phone number of Kim is there three times.", "course: title teacher phone; f Chess Kim 555-01; f Go Kim 555-01; . Poetry Lou 555-02; f Logic Kim 555-01"],
    ["Kim gets a new phone, and somebody forgets a row. Which number is right?", "course: title teacher phone; w Chess Kim 555-77; w Go Kim 555-77; . Poetry Lou 555-02; w Logic Kim 555-01"],
    ["With a second table, each number is at one place.", "course: title teacher; . Chess Kim; . Go Kim; . Poetry Lou; . Logic Kim", "teacher: name phone; d Kim 555-01; d Lou 555-02"],
    ["A change is easy now.", "course: title teacher; . Chess Kim; . Go Kim; . Poetry Lou; . Logic Kim", "teacher: name phone; f Kim 555-77; . Lou 555-02"],
  ),
  "sql_design/open_loans": tableStory(
    "A view is a saved query",
    ["The view shows the loans that are still open.", "loan: book member returned; d Emma Fay NULL; . Kokoro Ben 04-02; d Dracula Ana NULL", "open_loan: title name; . Emma Fay; . Dracula Ana"],
    ["Fay brings Emma back. The table changes ...", "loan: book member returned; f Emma Fay 04-20; . Kokoro Ben 04-02; d Dracula Ana NULL", "open_loan: title name; . Emma Fay; . Dracula Ana"],
    ["... and the next question to the view has the new answer.", "loan: book member returned; . Emma Fay 04-20; . Kokoro Ben 04-02; d Dracula Ana NULL", "open_loan: title name; f Dracula Ana"],
  ),
  "sql_design/remember_moves": tableStory(
    "AFTER UPDATE OF town ON member",
    ["Ana lives in Porto.", "member: id name town; . 1 Ana Porto; . 2 Ben Oslo", "moved: member old new"],
    ["UPDATE member SET town = 'Rome' WHERE id = 1", "member: id name town; f 1 Ana Rome; . 2 Ben Oslo", "moved: member old new"],
    ["The trigger runs at once, and writes a row into the other table.", "member: id name town; . 1 Ana Rome; . 2 Ben Oslo", "moved: member old new; f 1 Porto Rome"],
  ),
  "sql_design/find_user": tableStory(
    "SELECT … WHERE user = 77",
    ["Without an index: look at every row.", "page_view: row user; w 1 37; f 2 77; w 3 11; w 4 48; w 5 85; f 6 77"],
    ["The index is sorted by the user, and knows the rows.", "page_view: row user; . 1 37; . 2 77; . 3 11; . 4 48; . 5 85; . 6 77", "index: user row; . 11 3; . 37 1; . 48 4; . 77 2; . 77 6; . 85 5"],
    ["Find 77 in the index as in a phone book, and go directly to the rows 2 and 6.", "page_view: row user; . 1 37; d 2 77; . 3 11; . 4 48; . 5 85; d 6 77", "index: user row; . 11 3; . 37 1; . 48 4; f 77 2; f 77 6; . 85 5"],
  ),
  "sql_design/two_columns": tableStory(
    "An index for (user, day)",
    ["An index for the user only: the rows are found, but their days are mixed.", "index: user day; . 76 06-20; f 77 02-14; f 77 01-03; f 77 01-09; . 78 01-01"],
    ["With both columns, equal users are sorted by the day.", "index: user day; . 76 06-20; d 77 01-03; d 77 01-09; d 77 02-14; . 78 01-01"],
  ),
  "sql_design/visits_in_march": tableStory(
    "Which rows are from March?",
    ["substr(day, 1, 7) must be calculated for each row of the index.", "index: day; w 2024-02-28; w 2024-03-01; w 2024-03-15; w 2024-03-31; w 2024-04-01; w 2024-04-02"],
    ["day >= '2024-03-01': jump to the first one ...", "index: day; . 2024-02-28; f 2024-03-01; . 2024-03-15; . 2024-03-31; . 2024-04-01; . 2024-04-02"],
    ["... and read until day < '2024-04-01' is false.", "index: day; . 2024-02-28; d 2024-03-01; d 2024-03-15; d 2024-03-31; w 2024-04-01; . 2024-04-02"],
  ),
  "sql_mystery/find_report": story(
    "Six questions lead to the cup",
    ["First: what has happened?", "= what?", "steps: report there? traces calls lies cup | f....."],
    ["Every answer makes the list of suspects shorter.", "= who was there, and whose traces are these?", "steps: report there? traces calls lies cup | dff..."],
    ["Then you look for a motive, and for a lie.", "= who knows a buyer, and who has lied?", "steps: report there? traces calls lies cup | dddff."],
    ["And at the end, you follow the cup.", "= where is it?", "steps: report there? traces calls lies cup | dddddf"],
  ),
  "sql_mystery/who_was_there": story(
    "Was somebody there between 2 and 4?",
    ["The hours from 2 to 4 are marked.", "hour: 0 1 2 3 4 5 | ..ff.."],
    ["Came at 1, gone at 3: the first visit overlaps.", "hour: 0 1 2 3 4 5 | ..ff..", "A: . x x . . . | .dd..."],
    ["Came at 0, gone at 2: just too early.", "hour: 0 1 2 3 4 5 | ..ff..", "A: . x x . . . | .dd...", "B: x x . . . . | ww...."],
    ["Came at 4: too late.", "hour: 0 1 2 3 4 5 | ..ff..", "A: . x x . . . | .dd...", "B: x x . . . . | ww....", "C: . . . . x x | ....ww"],
    ["Came at 1, gone at 5: both are outside, and it still overlaps!", "hour: 0 1 2 3 4 5 | ..ff..", "A: . x x . . . | .dd...", "B: x x . . . . | ww....", "C: . . . . x x | ....ww", "D: . x x x x . | .dddd."],
  ),
  "sql_mystery/footprint": scanStory(
    "All three traces must fit",
    "person: name size club there",
    ["A 42 chess yes", "B 42 orchestra no", "C 42 orchestra yes", "D 38 orchestra yes"],
    "suspect: name",
    ([name = "", size, club, there]) => (size !== "42" ? [null, "The shoes are too small."] : club !== "orchestra" ? [null, "Not in the orchestra."] : there !== "yes" ? [null, "Was not there."] : [name, "All three fit."]),
    "One condition after the other makes the list shorter.",
  ),
  "sql_mystery/frequent_calls": tableStory(
    "Group the calls, then look at the groups",
    ["Who has called this number?", "phone_call: caller; . A; . B; . A; . C; . A; . C", "groups: caller calls"],
    ["Count the calls of each person.", "phone_call: caller; f A; f A; f A; c C; c C; . B", "groups: caller calls; f A 3; c C 2; . B 1"],
    ["Once can be a mistake. Twice cannot.", "phone_call: caller; m A; m A; m A; m C; m C; m B", "groups: caller calls; d A 3; d C 2; w B 1"],
  ),
  "sql_mystery/false_alibi": joinStory(
    "alibi LEFT JOIN receipt",
    "alibi: name shop",
    ["A bakery", "B cinema", "C bakery"],
    "receipt: name shop",
    ["A bakery", "B bakery", "A cinema"],
    (alibi, receipt) => alibi[0] === receipt[0] && alibi[1] === receipt[1],
    "joined: name receipt",
    (alibi, receipt) => alibi[0] + " " + (receipt === null ? "NULL" : "yes"),
    { pair: ([name = "", shop = ""], count) => (count > 0 ? "The " + shop + " knows " + name + "." : name + " says " + shop + ", but there is no receipt from it."), end: "Who has NULL has a doubtful alibi.", outer: true },
  ),
  "sql_mystery/find_cup": graphStory(
    "Follow the bag",
    "A 0 0, B 100 0, C 200 0, D 300 0, X 100 80, Y 200 80",
    ["Two bags go from hand to hand. Which one is the right one?", "A>B, B>C, C>D, X>Y", "A:f"],
    ["A has given it to B.", "A>B, B>C, C>D, X>Y", "A:d B:f", "A>B:f"],
    ["B has given it to C, and so on.", "A>B, B>C, C>D, X>Y", "A:d B:d C:f", "A>B:d B>C:f"],
    ["D has given it to nobody. So D still has it.", "A>B, B>C, C>D, X>Y", "A:d B:d C:d D:f", "A>B:d B>C:d C>D:f"],
  ),
};
