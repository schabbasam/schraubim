
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- the slider functions well, but doesnt look good. i cant seem to find the right colors (also for hover)
    - all in all the slider.slint definitely needs a clean up
    - maybe i need to reuse the drag preview color parsing to create adjusted on hover track-brush colors.
- find proper animation for the slider that feels responsive and good
- max zoom out should be exactly enough to fit the whole timeaxis without scroll

## future features
- i want to make the Slider better. a little vertical line would be great, similar to this material design
    - but i somehow want to keep the gradient
- Recurrence (important, core feature, but only do this after fixing other stuff)
    - in task attributes, a little section with selectable days for a week, and something like "repeat every x weeks/days", im not sure how to design the ui
    - automatically create the tasks on the days of the recurrence when planned, and make them all change at the same time if one gets changed (for example resize or repositioning)
    - this needs to be more thought trough, i just know that this feature should be implemented at some point
- sort the widgets folder into subfolders, if possible. it is very full already
- little pills or tabs in TaskPanel on top to sort/filter after categories
- add icons if possible, and make the time displayed in scheduled TaskBlocks more interesting (icons, cool unique font or something very creative but still functional)
- make the focus and hover look for IconButton and all other widgets look the same with the same border, animation, color and background
- pills
    - inactive pills have: border color = font color = category color, and background is dark or something
    - active pill has: background = category color, text and border are normal
    - important: the text should always be good to read
- any task duration should be allowed, also odd numbers
    - if the zoom exceeds a certain treshhold, the zoom is free per minute
    - if it is pretty zoomed out, make them resize and positioning snap in 5 or 10 min intervals
- the markings of TimeAxis should roughly also drawn in the week columns (not every tick, for example every half hour is enough)
- if a task height is very small (in pixels), make the title text font size smaller
- task blocks should have the exact dimensions in the TaskPanel as they will in WeekView (remove min height setting)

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
- make setting for wether the resize-step and positioning step should get smaller with zoom or not

## notes
- somehow the text is ok now, it isnt blurry
- the duration-step should be updated like so:
    - just like the max length values, it should be synced with the rust backend
    - it is the same as resize-step (or should it be different?)
