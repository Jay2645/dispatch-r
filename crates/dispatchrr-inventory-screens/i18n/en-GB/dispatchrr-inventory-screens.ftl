### This file has the text for the Find screen. The screen lists the layout's
### cars and locomotives.

# This name is in the list of jobs. In the workshop, a person looks after the
# layout's cars and locomotives. The bar along the bottom of a phone's screen
# shows this name too. Only one short word fits there.
inventory-shop = Workshop

# Dispatch-R's first page shows this text below the name of the job.
inventory-shop-summary = Find, fix, and store equipment

# The browser's tab shows this title.
inventory-find-title = Find - Dispatch-R

# Screen readers announce this name for the screen and for its search box.
inventory-find = Find

# This hint is inside the empty search box.
inventory-find-hint = Find…

# The page downloads the list of cars and locomotives from the computer that runs
# Dispatch-R. People see this while they wait for the list.
inventory-getting-list = Getting your cars and locomotives…

# If the server answers but the page gets no list, people see the first of these
# two paragraphs. If the page gets no answer, people see both paragraphs and the
# button.
inventory-no-list = Can't get your list.
inventory-check-connection = Check that this device is online and that the computer running Dispatch-R is on.
inventory-try-again = Try again

# If the page cannot get a newer list, the list stays on the screen and one of
# these messages is above it. The first message is for a broken connection. The
# second message is for a server that answers without a list. $date is the date of
# the list, such as Wednesday, November 25. $time is the time of day, such as
# 8:15 PM.
inventory-no-connection = No connection. This list is from { $date }, { $time }.
inventory-no-newer-list = Can't get a newer list. This list is from { $date }, { $time }.

# If the server cannot open the folder with the layout's records, people see
# these two paragraphs in place of the list.
inventory-no-folder = Can't open the layout's folder. Check that its drive or shared folder is connected.
inventory-no-folder-yet = Your cars will show here once it can be read.

# A car or locomotive can have a label with a code on it. This button lists the
# cars and locomotives that still need a label. $count is how many of them there
# are.
inventory-still-to-label = Still to label { $count }

# If a search finds nothing, people see one of these messages. $text is the text
# in the search box.
inventory-nothing-matches = Nothing matches “{ $text }”.
inventory-no-items = This layout has no cars or locomotives yet.
# If the Still to label button is on, people see one of these messages instead.
inventory-nothing-to-label-matches = Nothing that is still to label matches “{ $text }”.
inventory-nothing-to-label = Nothing is left to label.

# If a search has more matches than fit on one page, this message is above the
# list. If the number changes, screen readers announce this message.
inventory-matches =
    { $count ->
        [one] { $count } match
       *[other] { $count } matches
    }

# The name of the list and the headings of the columns are hidden on the screen.
# A screen reader still reads them out loud.
inventory-list = Rolling stock
inventory-road-number-and-model = Road number with model or type
inventory-label = Label
inventory-kept-at = Kept at
inventory-remarks = Remarks

# The Label column shows this if a car or locomotive needs a label.
inventory-no-label = No label

# The Kept at column shows where a car or locomotive is. For a case in a storage
# bin, $outside is the bin and $inside is the case.
inventory-place-inside = { $outside } › { $inside }
inventory-place-unknown = Place unknown
# If a car or locomotive is lost, $place is the last place that was recorded.
inventory-last-place = Place unknown. Last recorded place: { $place }
inventory-no-place = No place recorded

# The Remarks column shows this for a car or locomotive in the workshop. $shop
# is the name of the workshop or of a track in it. People often name a workshop
# track after a problem, such as Broken coupler.
inventory-in-the-shop = In the workshop: { $shop }
# If a car or locomotive is lost, the Remarks column shows this in place of the
# message above.
inventory-last-in-the-shop = Last recorded in the workshop: { $shop }

# The Remarks column shows this if a car or locomotive is marked as out of
# service but is not in storage or in the workshop.
inventory-out-of-service = Out of service

# The Remarks column also has these messages about a DCC record. A DCC record
# describes the decoder in a locomotive or a car. For example, it lists the
# decoder's address.
inventory-dcc-unreadable = DCC record cannot be read
inventory-no-dcc-record = No matching DCC record
inventory-only-dcc-record = Only a DCC record

# These two buttons are below the list. The page number is between them.
inventory-previous = ‹ Previous
inventory-page = Page { $page }
inventory-next = Next ›

# Screen readers announce these names for the group of page buttons and for the
# two buttons in it. The name of a button has to start with the word that is on
# the button. If a person controls the screen by voice, they press a button by
# saying the word that they see on it.
inventory-pages = Pages
inventory-previous-page = Previous page
inventory-next-page = Next page
