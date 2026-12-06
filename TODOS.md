
# this is just my lil scratchpad where i dump my todos and known problems

## problems (not all of these are more important than future features right now)
- animations are a little ungood (look at the comment in task-panel.slint); low priority
- on the custom monospace font, the font-weight setting doesnt work (nothing changes)
    - a fix could be using the static variants that come with it when you download the font
    - i have a few variants, like RobotoMono-Bold.ttf and SemiBold

## future features
- i have a really cool idea for a color picker (low priority)
    - a ring with a color spectrum and a little line/slice as an indicator
    - a triangle inside the ring with one corner color (with indicator in that position of the ring), one corner black, and one cornder white
    - the triangle can be rotated to pick a color from the ring
    - the triangle also has a little movable dot that can be dragged (or clicked) anywhere inside the 3 point gradient
    - im not sure if this is way too overkill or even doable in the first place or if it is intuitive
- clean up and sort theme.slint, and try to reduce numbers (make properties point at each other if it makes sense)
- the markers on time-axis should have the border color of the task (for more contrast)
- also add a month view, like a standard calendar, and briefly show the names and color of the tasks in them (maybe scrollable)
- duplicate tasks or copy them somehow
- drop down menu in top bar or something to select how many days should be shown at once
- checklist view
- settings popup with every setting
- feature tour on first start
- multiple language support (english and german)
- idk how its called but these little texts when you keep hovering a ui element (oh theyre called tooltips)
- make setting for wether the resize-step and positioning step should get smaller with zoom or not

## the most important things i should do
- MOST IMPORTANT: make the web preview zoom to the browser window and github workflow to make builds for all three os (right now it fails)
- the monospace font thing
- mark checked tasks with a little icon and less opacity
- sort theme.slint
- delete task function (next to duplicate button)
- go to today if clicked on the clock text in the top bar
- settings panel
    - a popup that opens in the middle of the screen
    - doesnt close when clicked outside
    - opacity change or even blur in the background
    - there should be options to adjust every color and other useful little settings
    - obviously save it in the json too
- a little feature tour
    - similar to settings popup, but smaller
    - left a screenshot, right a few bullet points with heading
    - next and previous buttons
    - the first slide should be a welcome
    - also mention that the saving only works for native app (not on the web)

