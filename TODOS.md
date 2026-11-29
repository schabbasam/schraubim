
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- scrollbar
    - border for the scrollbar in the weekview on the left
    - no gap between it and window edge (!)
    - it is fine as is in the TaskPanel
- the slider functions well, but doesnt look good. i cant seem to find the right colors (also for hover)
    - all in all the slider.slint definitely needs a clean up
    - maybe i need to reuse the drag preview color parsing to create adjusted on hover track-brush colors.
- find proper animation for the slider that feels responsive and good
- time axis marks dont align with resize and postion steps of TaskBlocks even though they are both 10min steps

## future features
- Category (later, will take long)
    - add a little icon selector and save it (kinda big addition, will take some time),
    i mean a little icon rectangle and when you click on it a popup menu appears where you can search
    a selection of icons and select it, the icons are monocolered and adjust to the background of the category/task
    and make the logic so that if it just uses all the icons with their names from a fixed directory, for example
    /ui/assets/icons/
- Recurrence (also later)
    - in task attributes, a little section with selectable days for a week, and something like "repeat every x weeks/days", im not sure how to design the ui
    - automatically create the tasks on the days of the recurrence when planned, and make them all change at the same time if one gets changed (for example resize or repositioning)
    - this needs to be more thought trough, i just know that this feature should be implemented at some point
- proper weekday names + date for the columns in weekview and slightly highlight the current day
- little buttons on the top bar (left and right) to move to next/previous week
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
- replace all fixed sizes with adjustable properties, if possible and if it makes sense (high priority!)
- in all color textedit inputs, make the # at the beginning "undeletable" and change the max-length to 6
- display the category (with icon later) in the TaskBlock, only if enough space
- little pills or tabs in TaskPanel on top to sort/filter after categories
- put the status message somewhere with more visibility, but somewhere where it doesnt get covered by open popups
- color preview in category creation popup
- maybe outsource the category creation popup into an own file
- borders for TaskBlocks, adjusted after their color (including the resize handle color)
- make the popups stand out a little more so you see that it is an open popup,
  for example with very noticable borders, and also a little x in the corner to close it
- make the task-block-width adjust to app window width and also height (high priority!)
    - make max zoom out so that the whole timeaxis fits into window height
    - in the previous try, i failed because of some loop because the non fixed window width depended on task-block-width and vice versa
    - while im at it, also fix the little gap between the right most scroll bar and window edge

## very distant future features
- also add a month view, like a standard calendar, and briefly show the names and color of the tasks in them (maybe scrollable)
- duplicate tasks or copy them somehow
- drop down menu in top bar or something to select how many days should be shown at once
- there should be two types of scheduled tasks:
    - normal tasks with fixed times
    - tasks that are planned for a specific day but without concrete timeing
        - these may still have a duration
        - could be stored on top or in the DayHeaders, only shown if collapsed or scrolled above the headers
        - if tasks are dropped into month view in a day, they also land there
        - differenciate slightly, for example rounded corners for tasks without fix times
- checklist view
- visualize if a TaskBlock is done
- little indicator that is on the current time
- permanently save the tasks, maybe in a sql database, but should be single file to make syncing easier
- settings popup with every setting
- feature tour on first start
- multiple language support (english and german)
- idk how its called but these little texts when you keep hovering a ui element

## notes
- somehow the text is ok now, it isnt blurry
- the duration-step should be updated like so:
    - just like the max length values, it should be synced with the rust backend
    - it is the same as resize-step (or should it be different?)
