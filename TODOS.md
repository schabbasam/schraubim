
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- drag preview turns invisible on the scroll edges (but still drops fine though) (2. priority)
- add icons if possible, and make the time displayed in scheduled TaskBlocks more interesting (icons, cool unique font or something very creative but still functional) (1. priority)
    - there is a problem with that right now
    - first, the font is kinda small, especially on a low res monitor like mine
    - and sometimes the text is too wide
    - there should be something like icon only shows if wide enough and if the window/task-block-width is narrow, try to fit it in two rows, without icon
    - meaning there should be three modes:
        1. narrow, times are in two rows, no icon
        2. mid, times are in one row, no icon
        3. very wide (wide enough to not look cluttered), one row and icon
- all the texts in TaskBlock are way too close to the borders when elided, so that the first letter is cut off, if it doesnt fit anyways, it should have a little padding on the left and right

## future features
- Recurrence (important, probably needs a big rework for everything) (3. priority)
    - in task attributes, a little section with selectable days for a week, and something like "repeat every x weeks/days", im not sure how to design the ui
    - automatically create the tasks on the days of the recurrence when planned, and make them all change at the same time if one gets changed (for example resize or repositioning)
    - this needs to be more thought trough, i just know that this feature should be implemented at some point
- any task duration should be allowed, also odd numbers
    - if the zoom exceeds a certain treshhold, the zoom is free per minute
    - if it is pretty zoomed out, make them resize and positioning snap in 5 or 10 min intervals
- the markings of TimeAxis should roughly also drawn in the week columns (not every tick, for example every half hour is enough)
- reorganize everything in ui/ from scratch because things some things that shouldnt belong together are in the same folder, and i mean every file, not just widgets (0. priority)
- there should be a min task duration, something like 5 min is appropriate
- when resizing, show little indicators in the time axis with the positions of start and end
- i have a really cool idea for a color picker
    - a ring with a color spectrum and a little line/slice as an indicator
    - a triangle inside the ring with one corner color (with indicator in that position of the ring), one corner black, and one cornder white
    - the triangle can be rotated to pick a color from the ring
    - the triangle also has a little movable dot that can be dragged (or clicked) anywhere inside the 3 point gradient
    - im not sure if this is way too overkill or even doable in the first place or if it is intuitive
- clean up and sort theme.slint, and try to reduce numbers (make properties point at each other if it makes sense)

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
