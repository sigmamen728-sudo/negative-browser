# Negative Speed Engine

- The initial window and empty tabs use Win32 controls. The first navigation starts WebView2 through completion callbacks on its STA. A single environment and a shared local profile back all loaded tabs. Controller creation is serialized and the selected tab has priority.
- Switching hides the previous controller, resumes the selected one, and updates its bounds. The controller and DOM are retained, preserving form and scroll state. Only the selected controller is resized during live window resizing.
- Chromium owns DNS, connection pooling, HTTP negotiation, resource prioritization, and the HTTP cache. NEGATIVE sends no speculative requests and leaves runtime protocol selection, hardware acceleration, media support, and sandbox settings at their defaults. See [WebView2 performance guidance](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance).
- The first rendered tab starts a 10-second timer. WebView2 supplies the profile's process IDs, and a worker samples process CPU and working set. The worker blocks between samples. Closing the final rendered tab stops the timer and releases the worker. Summed working sets can count shared pages more than once. CPU is normalized to total logical CPU capacity and is an estimate across surviving sampled processes.
- Completed top-level navigations of at least three seconds are labeled **Slow**. Navigation duration can reflect network, server, or page work. It does not attribute CPU to a tab.
- Balanced mode initially waits five minutes of inactivity. Aggressive mode waits two minutes. Under pressure, those delays drop to two minutes and 45 seconds, respectively. Pressure means the configured working-set trigger, at least 85% system memory use, or two consecutive CPU samples at or above 10% of machine capacity. At most one eligible tab starts suspending per tick. Visible, loading, audible, downloading, and user-exempt tabs are skipped. Idle tabs may still be running silent activity, so suspension starts off. See [WebView2 TrySuspend and Resume](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_3).

## Reproduce the comparison

The Windows harness uses Python 3.10+ and psutil. It creates isolated profiles for each browser, serves the same fixture on loopback and rotates browser order. Run it with the same display configuration, power mode, and background workload for each browser.

```powershell
python -m pip install psutil==7.2.2
python bench\benchmark.py --negative path\to\negative.exe --edge path\to\msedge.exe --firefox path\to\firefox.exe --repeat 3 --idle-seconds 10 --work-dir path\to\scratch --output results.json
```

Default mode requires an unlocked desktop and foreground input. The harness sizes each window, uses the same keyboard navigation, alternates two loaded tabs six times, and sends five Page Down events. It records input to the load beacon, Navigation Timing, input to visibility plus two animation frames, scrolling frame intervals, scroll distance, and process-tree CPU and working set. The frame measurement is a page-side rAF proxy. Tab switching includes loopback beacon delivery and does not measure compositor presentation directly.

Use `--launch-only` where foreground input is unavailable. It measures startup and idle on the blank window, followed by an independent fresh-profile launch directly to the fixture. It records process launch to the load beacon, in-document Navigation Timing, and idle CPU/RAM with one loaded tab.

Use `--scroll-only` for a page-side workload that scrolls the same distance over the same period in each browser. This measures script-driven scrolling frame callbacks without relying on foreground keyboard input.

Startup is process creation to a visible, responsive top-level window. Fresh-profile startup does not flush Windows' filesystem cache. Warm relaunch restarts the process with the same profile. Benchmarks do not measure a reboot-cold system. The loopback fixture isolates browser overhead from internet latency and does not test HTTP/2 or HTTP/3.
