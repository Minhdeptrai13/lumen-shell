# Lumen Shell performance measurements

No CPU or memory measurements are published yet. CI builds and tests the program,
but it is not a Windows desktop benchmark; do not treat upstream Smooth figures
as Lumen Shell results.

## Reproducible idle measurement

Run this on a Windows 11 desktop after downloading the CI artifact:

1. Start `lumen.exe --try`. Keep the Windows taskbar; do not enable taskbar
   replacement for this measurement.
2. Close Lumen Shell panels and popovers. Leave the shell running at rest for
   five minutes so startup and cached work settle.
3. In Task Manager, open **Details**, enable the **CPU**, **Memory (active
   private working set)**, and **Commit size** columns if available, and record
   the `lumen.exe` row. If the guard/helper process is visible, record it
   separately rather than silently adding it to the main process.
4. Sample CPU once per second for 60 seconds (Task Manager or Performance
   Monitor). Report the average and 95th percentile; record memory at the start
   and end. Note Windows build, CPU, RAM, display count/resolution/scale, app
   version, and whether other apps were active.
5. Repeat after opening the Home panel with media, timer, stash, and
   notifications enabled. Report this separately from idle.

Do not include a measurement if the system was still starting, updating, or
running a benchmark in the background. A user-provided capture or the table
below is needed before adding measured numbers.

## Results

| Date | Windows build / hardware | Scenario | CPU avg / p95 | Private working set start / end | Commit start / end | Run link or notes |
| --- | --- | --- | --- | --- | --- | --- |
| — | Not measured on a Windows desktop | — | — | — | — | Awaiting user-provided measurement |

## Existing scheduling safeguards

- Expensive process sampling is demand-driven. With no visible meter and no
  meter widget open, `measure_every` returns `None`, cancelling the stats tick.
- Stats sampling backs off to 2 seconds at rest (5 seconds when a game is
  detected); an open meter is sampled once per second.
- The one-second UI tick is scheduled only for a running timer or visible
  playing-media progress/card; lyrics line changes are scheduled at the next
  line rather than redrawing continuously.
- These are source-level behaviors and unit-test coverage, not a claim about
  measured CPU/RAM on a desktop.
