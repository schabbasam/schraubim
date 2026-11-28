
# this is just my lil scratchpad where i dump my todos and known problems

## problems
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- scrollbar
    - border for the scrollbar in the weekview on the left
    - no gap between it and window edge (!)
    - it is fine as is in the TaskPanel
- the slider functions well, but doesnt look good. i cant seem to find the right colors (also for hover)
    - all in all the slider.slint definitely needs a clean up
    - maybe i need to reuse the drag preview color parsing to create adjusted on hover track-brush colors.
- find proper animation for the slider that feels responsive and good

## future features
- Category
    - make the popup look decent
    - add a little icon selector and save it (kinda big addition, will take some time),
    i mean a little icon rectangle and when you click on it a popup menu appears where you can search
    a selection of icons and select it, the icons are monocolered and adjust to the background of the category/task
    and make the logic so that if it just uses all the icons with their names from a fixed directory, for example
    /ui/assets/icons/
    - dropdown selection menu for the category, for that also create a custom perfectly fitting widget like the
    ones in ui/widgets, and make them toggle through the categories with mouse wheel
- edit mode
    - should load the attributes of a task if clicked on
    - uncollapse the attributes panel if it isnt already
    - all the rust logic
- duration
    - increments should be standardized and fixed in a variable, standard should be 10min
    - the default duration should be the text set in the duration input spinbox by default
- a little button in the top bar that reorganizes the TaskPanel columns to use the least height (distributes evenly)
- put the timer and stuff that are currently in lib.rs into a fitting place, that was just temporary
- use an svg for the lock icon
- sort the widgets folder into subfolders, if possible. it is very full already
- replace all fixed sizes with adjustable properties, if possible and if it makes sense
- in all color textedit inputs, make the # at the beginning "undeletable" and change the max-length to 6

## notes
- somehow the text is ok now, it isnt blurry
- the duration-step should be updated like so:
    - just like the max length values, it should be synced with the rust backend
    - it is the same as resize-step (or should it be different?)
