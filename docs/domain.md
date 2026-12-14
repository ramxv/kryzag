# Kryzag - Study App

## Description

Kryzag is a study app whose main purpose is to track time for studying, following the pomodoro technique principle. However, is not strictly following the classic 25/5 structure.
The user is the one in charge of settings his own time blocking.

## Filosofy

- Minimal, simple, useful and non-distracting study app.

## Business rules

### 0. Kryzag General App Rules

- Always open the app maximized.
- Zen mode option.
- Focus music: plays the user's own music from a local folder while they focus, and pauses on breaks.
- Themes:
	- Eos
	- Gruvbox
	- Helios
	- Igui (with a choice of accent colour)
	- Kryeohs
	- Selene

### 1. Time block System

- The app will have suggested time blocking for studying. But, is the user whose going to decide and configure its own time blocking system.
- Time block components:
	- Name for the time block, e.g., `Math Study`, `Work Session`.
	- Session:
		- First time block is going to be named: `focus block`.
			- The `focus block` will always be grater than the `brake block`.
			- Once the `focus block` time is due it will trigger a notification + sound, and will automatically start a 10 seconds countdown to start the `brake block`.
		- Second time block is going to be names: `brake block`.
			- The `brake block` will always be smaller than the `focus block`.
			- Once the `brake block` time is done, the app will ask the user if he want to continue with the time block system.
				- if yes, then create another session with the same time configuration from the original session.
				- if not, ask the user to save the session or not.
		- Task note taking was removed from scope on 2026-11-10 (not worth it for a minimal app).
	- Actions:
		- Save the time block system configuration.
		- Do not save the time block system configuration.
		- Pause time.
		- Reasume time.
		- Reset time.
- Edge Cases
	- What happens if the user pauses during the 10-second countdown?
		- if the user pauses on the 10-seconds countdown. We will ask the user if he wants to continue with the session or end it.
	- Does Reset restart the current interval or the entire session?
		- Restart the current interval.
	- What exactly is saved when the user chooses Save?
		- It's saved: the time block configuration and the session name.
	- Does a session need to finish an entire focus/break cycle to count as completed?
		- Yes.
	- What happens when Kryzag is closed during a running session?
		- It'll save the last time configuration and ask the user if he wants to continue the last session or start a new one.
	- Can the user skip a break?
		- Yes. if it feels like to skip it, its available that possibility too.
### 2. History of time block system

- The app will have a history of past study sessions (saved runs: name, date, focus/break, cycles, focus time, completed or not).
- Saved and suggested time blocks are listed in the setup screen as presets to start from (decided 2026-11-10).
