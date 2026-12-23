### Dispatch-R looks for these words in the names that people give locations and
### tracks. The words help it suggest a role for each place, such as storage or
### shop.
###
### Write one word or phrase on each line, in lowercase. List the words that
### modelers use in your language, including words borrowed from English. Your
### list can be longer or shorter than the English list. Dispatch-R matches
### whole words, so list every form that people use, such as plurals.

# Words in the name of a place that stores equipment, such as "Shelf 2".
equipment-storage-words =
    storage
    shelf
    shelves
    box
    boxes
    tote
    totes
    drawer
    drawers
    cabinet
    cabinets
    tub
    tubs
    bin
    bins
    bag
    bags
    case
    cases

# Words in the name of a place where people repair equipment. A "RIP track" or a
# "bad order track" holds cars that need repair.
equipment-shop-words =
    shop
    shops
    repair
    repairs
    rip
    bad order
    bad orders
    workbench
    workbenches
    workshop
    workshops

# Some shops have a track for one type of problem. Its name might be "Broken
# coupler". List words for the problem, such as "broken" or "too light". Do not
# list a part on its own, such as "coupler".
equipment-fault-words =
    broken
    missing
    loose coupler
    loose couplers
    loose wheel
    loose wheels
    bent
    cracked
    damaged
    derails
    bad coupler
    bad couplers
    bad wheel
    bad wheels
    stalling
    too light

# Words in the name of a shop track for one step of the work, such as "Needs
# programming" or "Paint". An "Intake" track holds new equipment until its first
# check.
equipment-stage-words =
    intake
    programming
    test
    testing
    paint
    painting
    decals
    weathering

# People often add these words to the name of a storage or shop location, such
# as "basement" in "Basement shelf". Do not list words that companies use in
# their names. A place called "Acme Storage" could be an industry on the layout.
# "Go" and "carry" are in this list because of names such as "Go bag" and "Carry
# case".
equipment-neutral-words =
    track
    tracks
    room
    basement
    garage
    attic
    closet
    my
    the
    left
    right
    top
    bottom
    go
    carry
