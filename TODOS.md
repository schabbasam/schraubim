
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- on the custom monospace font, the font-weight setting doesnt work (nothing changes)
    - a fix could be using the static variants that come with it when you download the font

## future features
- i have a really cool idea for a color picker (low priority)
    - a ring with a color spectrum and a little line/slice as an indicator
    - a triangle inside the ring with one corner color (with indicator in that position of the ring), one corner black, and one cornder white
    - the triangle can be rotated to pick a color from the ring
    - the triangle also has a little movable dot that can be dragged (or clicked) anywhere inside the 3 point gradient
    - im not sure if this is way too overkill or even doable in the first place or if it is intuitive
- clean up and sort theme.slint, and try to reduce numbers (make properties point at each other if it makes sense)
- timeaxis marker marker should adjust to the color of the task + it should also show when it is being edited

- also add a month view, like a standard calendar, and briefly show the names and color of the tasks in them (maybe scrollable)
- duplicate tasks or copy them somehow
- drop down menu in top bar or something to select how many days should be shown at once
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
- idk how its called but these little texts when you keep hovering a ui element (oh theyre called tooltips)
- make setting for wether the resize-step and positioning step should get smaller with zoom or not

## notes

- the UI for untimed tasks needs improvement
    - there should be a little collabsable thing under the DayHeaders
    - if it is not collapsed/open:
        - list all the untimed tasks
        - no flickable
        - height should be exactly enough to fit all the untimed tasks
        - same height for the whole week
    - if collapsed:
        - show thin bar for each day that shows how much time is already planned for that day (for example 13.4/24h) + in brackets, show how many untimed tasks there are with the clock-fading.svg icon
        - dont forget to make it ellide properly just like the text in TaskBlock (with spacings left and right)
    - the button to open/close this should be in the space above the TimeAxis on the exact same cell as the little bar and the icon should be a triangle up/down and the clock-fading.svg
    - dont forget to put the make the borders and horizontal borders properly
    - a little animation for collapse just like TaskAttributes
