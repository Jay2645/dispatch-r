### This file has the text for the list of a layout's cars and locomotives.

# The name of the list and the headings of the columns are hidden on the screen.
# A screen reader still reads them out loud.
inventory-list = Rolling stock
inventory-road-number = Road number
inventory-type = Type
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
