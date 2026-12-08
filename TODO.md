# critterd roadmap

## What we are building

A persistent, animated terminal companion for Windows and Linux. It should be
enjoyable to interact with occasionally and pleasant to leave open as moving
wallpaper.

- Start with one named jellyfish in a terminal window with keyboard controls.
- Prioritize feeding, playing, responsive moods, and returning to the same pet.
- Aim for care every few days, with serious neglect taking a week or more.
- Let time pass while the app is closed; neglect can eventually cause death.
- Preserve a memorial after death and require explicit adoption of a new pet.
- Make the jellyfish drift through a calm scene before expanding the creature roster.

**First release:** one pet that feels alive, remembers you, and works on both
platforms. More creatures are the next expansion, not a prerequisite for enjoying it.

## Starting point

Already present in the source:

- [x] Separate application and pet-library crates.
- [x] Animated ASCII jellyfish with mood-specific faces and a dead appearance.
- [x] Pet attributes and bounded stat-changing methods.

The [application](critterd_src/critterd/src/main.rs) currently runs a scripted
animation: it cycles moods and eventually removes the pet's health. It does not
yet accept care input, save a pet, or simulate elapsed-time aging.

Keep building on the [pet library](critterd_src/critterd_pet/src/lib.rs).
Use the [existing sketches](ideas.txt) when it is time for another creature.

## How to use this list

- Work on one unchecked item in the current milestone at a time.
- Treat each checkbox as roughly one hour of work, not a deadline. Split it if
  it stops fitting; finish at a working stopping point rather than pushing through.
- End a session with a runnable demo, or a passing focused test for invisible work.
- Leave a one-sentence next action in the session bookmark below.
- Celebrate each milestone by using the result, even before the whole roadmap is done.
- New ideas go in the parking lot; they do not automatically become release requirements.

**Session bookmark**

- Current milestone: 1 - interact with Jelly.
- Next small action: replace the scripted mood/death sequence with a stable pet
  display showing its name and core needs.
- Last satisfying result: the jellyfish already animates and changes expression.

## 1. Interact with Jelly

**Payoff:** the animation becomes a pet you can affect.

- [ ] Remove the scripted mood/death countdown. Show name, health, hunger, and
  happiness alongside the existing animation.
- [ ] Define the core care rules: higher hunger means hungrier, feeding lowers
  hunger, and playing raises happiness. Give a new pet sensible starting values.
  Leave attack, defense, elements, scare, and surprise out of the care loop for now.
- [ ] Add cross-platform keyboard input without stopping animation: `f` to feed,
  `p` to play, and `q` to quit. Restore terminal state on normal exit and error.
  A terminal library such as `crossterm` is a candidate, not a required rewrite.
- [ ] Connect feeding and playing to stat changes and a short visible reaction.
  Keep actions useful without letting values exceed their bounds.
- [ ] Derive the resting mood from needs, with a documented priority when several
  needs compete. Let an action reaction briefly interrupt that mood.
- [ ] Add focused care/mood tests, including stat boundaries, and check that the
  terminal is usable after quitting.

**Done when:** I can open the app, feed and play with Jelly, see a response, and
quit cleanly. Real-time deterioration is not required yet.

## 2. Return to the same pet

**Payoff:** closing the terminal no longer means losing the companion.

- [ ] Add a first-run adoption flow that asks for a name. Later launches load that
  pet instead of constructing a fresh one.
- [ ] Define a versioned save format containing pet identity, core state, age, and
  last simulation-update time. Save state, not animation frames.
- [ ] Choose a standard per-user data location on Windows and Linux. Keep save
  files out of the repository and independent of the launch directory.
- [ ] Save after meaningful actions and on clean exit. Use a safe replacement
  strategy so an interrupted write does not destroy the previous valid save.
- [ ] Report invalid saves and read/write failures clearly. Do not silently replace
  an unreadable pet with a new one or overwrite an unsupported save version.
- [ ] Add save/load round-trip and failure-path tests; manually close and reopen
  the app from a different directory.

**Done when:** I recognize the same named pet and its state after restarting, and
a save failure is visible rather than looking like success.

## 3. Make it pleasant to leave open

**Payoff:** a calm little moving wallpaper, not just a stats demo.

- [ ] Separate animation timing from future care timing so frame rate will not
  determine how quickly a pet ages or gets hungry.
- [ ] Make the jellyfish drift slowly inside the available terminal area, using
  its dimensions to keep the drawing within bounds.
- [ ] Handle terminal resizing and very small windows gracefully.
- [ ] Add an ambient view with minimal chrome and a toggle for needs/help.
  Feeding and playing should still work; serious condition changes should remain
  discoverable without constant notifications.
- [ ] Avoid clearing the entire terminal every frame where practical. Check for
  distracting flicker, excessive redraws, and unnecessary busy looping.
- [ ] Leave it open during another activity and adjust movement speed, reaction
  duration, and clutter until the scene feels restful.

**Done when:** I genuinely want to leave the app open, can reveal controls when
needed, and can resize or exit without breaking the terminal.

## 4. Give care and absence meaning

**Payoff:** returning after a few days tells a small story.

- [ ] Write down an initial numeric care model: age units, hunger/happiness rates,
  sickness conditions, recovery, and health loss. Balance for check-ins every few
  days and serious neglect over a week or more, not hourly obligations.
- [ ] Implement one elapsed-time update in the pet library, independent of
  rendering and the system clock. Use it both while running and when loading a save;
  no background daemon is needed.
- [ ] Apply elapsed time before care actions and advance the saved update timestamp
  consistently. Cover repeated loads, a clock moving backward, and long absences;
  avoid double-counting time or simulating one frame per missed moment.
- [ ] Show worsening needs and sickness before death, and allow feeding/play to
  support recovery while the pet is alive. Show a brief return summary after an absence.
- [ ] Make death a persistent lifecycle state that ordinary feeding/play cannot
  undo. Display a memorial with the pet's name and age; preserve it when an explicit,
  confirmed adoption starts a new pet.
- [ ] Add simulated-time tests for a healthy few-day absence, prolonged neglect,
  recovery before death, and death across save/load. Check that elapsed time applied
  in small steps or one absence produces equivalent care outcomes.

**Done when:** closing the app does not pause aging, normal multi-day breaks fit
the intended pace, and prolonged neglect can lead to a memorial rather than a
silent reset. Verify this with simulated time instead of waiting real weeks.

## 5. Call it a usable first release

**Payoff:** a complete companion I can keep using and share.

- [ ] Try the full journey on Windows and Linux: adopt, care, switch to ambient
  view, resize, quit, reopen, simulate neglect, view a memorial, and adopt again.
- [ ] Fix any terminal cleanup, input, rendering, and save-path issues found on
  either platform. Keep the first-release layout usable in ordinary terminal sizes.
- [ ] Add Windows/Linux CI for the workspace's tests and build, plus formatting
  and lint checks, using the project's Rust toolchain.
- [ ] Update the README with build/run instructions, controls, save location,
  care pace, offline progression, and death/adoption behavior.
- [ ] Use the companion over several real check-ins and adjust pacing before
  considering the first release complete. Record only issues that affect this loop.

**Done when:** the same core experience works on both platforms and the documented
care routine matches actual use. No extra species or combat system is required.

## 6. A fresh creature, without starting over

**Payoff:** variety built on a finished care loop.

- [ ] Choose one next creature from the ghost, pig, or fish sketches.
- [ ] Add its idle animation and mood/death appearances.
- [ ] Share the existing care and persistence behavior; introduce only the
  species-specific rendering structure actually needed by the second creature.
- [ ] Offer the species during adoption and preserve it across restarts without
  breaking existing jellyfish saves. Keep one living pet at a time for this milestone.

**Done when:** I can adopt either creature and enjoy the same reliable experience
with a distinct personality on screen.

## Parking lot - not blockers

Revisit these only after the core companion is enjoyable:

- Further creatures, backgrounds, and animation variations.
- Growth, evolution, or unlockable appearances.
- Minigames beyond the basic play action.
- Battles, elemental interactions, and the existing combat-oriented stats.
- Multiple simultaneous pets.
- Shell integration, reminders, or a background service.
- Installer/package distribution beyond documented build/run instructions.
