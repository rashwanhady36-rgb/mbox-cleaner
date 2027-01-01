# The tour of the whole app. record.sh reads it, or another file of steps like it.
# shellcheck shell=bash
see '$'
type_cmd "1. Read the mail file (made-up sample mail)" "mbox-cleaner import sample.mbox"
key Enter; see "Imported 4"; shot "4 messages are now in a database" 2.5
key -l "clear"; key Enter; sleep 0.3
type_cmd "2. What takes the most space?" "mbox-cleaner report"
key Enter; see "Years"; see "2019"; shot "A summary: by suggestion, sender and year" 5
key -l "clear"; key Enter; sleep 0.3
type_cmd "3. Open the screen" "mbox-cleaner tui"
key Enter; see "Newsletters and mailing lists"; shot "Suggestions: the safest things to delete first" 3.5
key 2; see "news@shop.example"; shot "Press 2: senders, biggest first" 3
key Space; see "Marked: 2 messages"; shot "Press Space: marks 2 of the shop's 3 messages" 3.5
key Enter; see "Your receipt"; shot "Press Enter: the starred receipt (*) was NOT marked" 5
key BSpace; see "Messages Group"; shot "Back" 1.2
key 6; see "Invoice"; shot "Press 6: the largest messages" 3
key 2; see "Messages Group"; key e; see "Exported 2"; shot "Press e: writes the files. Nothing is deleted." 4
key q; sleep 0.5; key -l "clear"; key Enter; sleep 0.3
type_cmd "4. The Gmail search you paste yourself" "cat gmail-queries.txt"
key Enter; see "before:2019"; shot "You run this in Gmail and check the results" 4.5
type_cmd "And the list of what you marked" "cat marked.csv"
key Enter; see "Weekend deals"; shot "Done. Import, see, mark, export." 5
