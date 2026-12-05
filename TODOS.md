
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- all the texts in TaskBlock are way too close to the borders when elided, so that the first letter is cut off, if it doesnt fit anyways, it should have a little padding on the left and right
- on the custom monospace font, the font-weight setting doesnt work (nothing changes)
    - a fix could be using the static variants that come with it when you download the font
- sometimes the TaskBlock width doesn't fill the DayColumn width and it looks ugly (probably rounding error)

## future features
- i have a really cool idea for a color picker (low priority)
    - a ring with a color spectrum and a little line/slice as an indicator
    - a triangle inside the ring with one corner color (with indicator in that position of the ring), one corner black, and one cornder white
    - the triangle can be rotated to pick a color from the ring
    - the triangle also has a little movable dot that can be dragged (or clicked) anywhere inside the 3 point gradient
    - im not sure if this is way too overkill or even doable in the first place or if it is intuitive
- clean up and sort theme.slint, and try to reduce numbers (make properties point at each other if it makes sense)
- very annoying that min-duration and max-duration aren't set in the same way (one is in Theme, other is a MainWindow property)
- increase max zoom
- change TaskBlock default border color to be distinct from the vertical column borders, and the horizontal lines as well
- timeaxis marker marker should adjust to the color of the task + it should also show when it is being edited

- also add a month view, like a standard calendar, and briefly show the names and color of the tasks in them (maybe scrollable)
- duplicate tasks or copy them somehow
- drop down menu in top bar or something to select how many days should be shown at once
- there should be two types of scheduled tasks: (should be the next thing to do after bug fixing, very high priority)
    - normal tasks with fixed times
    - tasks that are planned for a specific day but without concrete timeing
        - these may still have a duration
        - could be stored on top or in the DayHeaders, only shown if collapsed or scrolled above the headers
        - if tasks are dropped into month view in a day, they also land there
        - differenciate slightly, for example rounded corners for tasks without fix times
- checklist view
- visualize if a TaskBlock is done
- little indicator that is on the current time
- permanently save the tasks (high priority!)
    - settings + theme should be saved too
    - best if it were just a single file for easier syncing (user manually does it)
    - should be a clean solution, im not sure wether i should use text to make it pastable into ai or sql
- settings popup with every setting
- feature tour on first start
- multiple language support (english and german)
- idk how its called but these little texts when you keep hovering a ui element
- make setting for wether the resize-step and positioning step should get smaller with zoom or not

## notes
