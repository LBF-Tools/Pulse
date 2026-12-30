# Pulse 0.78

A portable, single-window task manager for Windows 11 x64. Pulse runs as the current user, keeps process history in memory unless you export a table and exits when its window closes. It does not register a shortcut, install a service or replace Windows Task Manager.

## Run

Extract the [portable ZIP](dist/Pulse-0.78.0-win-x64.zip) and run **Pulse.exe**, or open [dist/Pulse.exe](dist/Pulse.exe) from a packaged workspace. This local development build is unsigned. The ZIP includes the [quick-start guide](tools/QuickStart.txt) and third-party notices. The executable runs on its own.

To open a filtered list directly, use a shortcut or run one of these commands from PowerShell in the extracted folder.

```powershell
.\Pulse.exe --search "is:hung"
.\Pulse.exe --search "cpu>5%"
.\Pulse.exe --search "pid:1234"
```

Replace 1234 with the PID of interest. Use one quoted, single-line search of up to 512 UTF-16 code units. The same [search rules](#finding-resource-usage) apply in the search box. You can edit or clear the search while Windows supplies the first list. **Esc** clears it. Pulse never automatically selects a process from a launch filter. Windows can expose command-line arguments to other local tools, so keep sensitive text out of shortcuts.

The process count shows an ellipsis while readings are pending. A CPU or peak CPU filter needs two readings. Once the readings arrive, an empty list shows the appropriate search hint.

The sidebar stays visible on all 13 main pages. Select **Windows** to find a document by title, **Not responding** to see processes with stalled windows or **All processes** to clear the filter. Click the menu icon at the top or press **F6** to switch between labels and icons. Hover over an icon for its name. Narrow windows use icons automatically and **F6** opens a menu with labels. Widening the window restores your choice.

Choose another page directly from the sidebar. Page shortcuts also work across the main views. For example, press **Ctrl+I** in Performance to inspect a CPU spike or **Ctrl+S** in Users to jump directly to Services. **Esc** returns to the previous process list and restores its search and selection when available. On a page with a search field, **Esc** clears that field first. Contextual inspectors and standalone compact monitors retain a return button.

Choose **List**, **Tree** or **Apps** above the table. The **…** menu beside the refresh rate holds theme and window settings. Right-click a row or select it and open **Actions** in the status bar. Double-click a process to see details. Choose **Inspect → Threads and waits** from the process menu for a snapshot of activity and dependencies.

Right-click the **CPU** or **Memory** card above the process list to see the top five processes across the whole system. Choose a name or press **1–5** to clear the filter and select that process in Tree. **Esc** dismisses the menu and leaves your view alone.

To flag high CPU or working set, press **Ctrl+Shift+A** on the process table. Choose a limit and click the bell beside the process count to see the matches. [How resource alerts work](#resource-alerts-in-044)

Press **Pause** or choose **Auto refresh → Pause list** to hold the process rows while the CPU and memory graphs keep moving. Press **F5** for one new snapshot or **Pause** again to restore the previous setting. Choose **Manual · F5** to hold the graphs as well. **Freeze order** keeps readings live and holds the row order.

For a small background meter, enable **… → Minimize to tray** and minimize Pulse. The left bar shows CPU usage and the right bar shows memory usage. Click the icon to restore the window. [More about the tray meter](#monitoring-from-the-windows-tray)

| Input | Action |
| --- | --- |
| Ctrl+R or … → Run new task | Start a program from any main page and optionally select the new process |
| F6 | Switch between labels and icons or open the menu in narrow windows |
| Up / Down, Home / End with sidebar focus | Move between destinations. Enter or Space opens the focused page. |
| Ctrl+P on a process | Pin or unpin this process instance |
| Ctrl+W on a process | Open Threads and waits |
| Ctrl+Shift+T on a process | Open Family usage to monitor the selected process and its descendants |
| Left / Right in Family usage | Rank by CPU, working set, read I/O or write I/O |
| Enter or double-click in Family usage | Reveal the selected member in Tree |
| Esc or Ctrl+Shift+T in Family usage | Restore the previous process view |
| Ctrl+Shift+W on a process | Show windows belonging to this process instance |
| Ctrl+W on the Windows page | Review a request to close the selected window |
| Space in Threads and waits | Switch between all inspected threads and waiting threads |
| Up / Down, Home / End, Page Up / Page Down | Navigate the thread list |
| Left / Right in Threads and waits | Move through longer wait chains |
| F5 in Threads and waits | Take a fresh snapshot of the same process |
| Esc or Ctrl+W in Threads and waits | Return to the live process list |
| Ctrl+D | Switch between light and dark for this session |
| Alt+Enter or right-click a live process → File and copy → File information | Check the digital signature and read the executable’s version, company, path, size, architecture and timestamps |
| Ctrl+1 / Ctrl+2 in File information | Switch between File details and Security |
| Ctrl+Shift+C in Security | Copy the SHA-256 hash when available |
| Ctrl+C, Ctrl+L or F5 in File information | Copy path, open the containing folder or refresh file information |
| Ctrl+J on a main page | Open Windows, or return to processes if Windows is already open |
| Enter or double-click in Windows | Restore and switch to the selected window |
| Ctrl+T in Windows | Show its owner in the process tree |
| F5 in Windows | Refresh titles and request a new process snapshot |
| Ctrl+J in File information | Reveal the process command line or return to the previous tab |
| Ctrl+A / Ctrl+C in the command text | Select all / copy the selection |
| Ctrl+Shift+H or … → Go to → App history | Start or revisit in-memory usage totals by executable |
| Enter in App history | Show running processes with the selected executable name |
| Ctrl+U or … → Go to → Users | Show Windows sessions, resource totals and top processes |
| ↑ / ↓, Home / End, Page Up / Page Down or mouse wheel in Users | Select a session |
| Enter or › in Users | Show processes in the chosen session |
| F5 in Users | Refresh the process snapshot and session names |
| Right-click a live process → Inspect → GPU activity | Inspect just that process on the selected adapter |
| Right-click → Manage → Suspend process | Confirm a temporary suspension |
| Right-click → Manage → Resume process or … → Resume all suspended | Release one or all suspensions held by this instance of Pulse |
| Ctrl+Shift+G or … → Go to → GPU monitor | Show graphics engines and memory |
| Left / Right, Page Up / Page Down in GPU monitor | Switch adapters or page through engines |
| Space or F5 in GPU monitor | Pause or resume sampling, or rescan adapters |
| Ctrl+Shift+M or … → Go to → Disk and network | Monitor disk and network transfer rates, or return to the overview |
| D or right-click the disk chart | Choose a disk, throughput, operations per second, response time or active time |
| A or right-click the network chart | Choose an adapter or change network rate units |
| Click a chart or press ↑ / ↓ in Disk and network | Inspect the same moment on both charts or move one sample earlier or later |
| Click a value or press 1 / 2 / 3 / 4 in Disk and network | Jump to the highest read, write, receive or send value in view |
| End or Live in Disk and network | Return to the newest rates |
| F5 in Disk and network | Reopen counters and reset the graphs, marker and observed totals |
| Ctrl+Shift+P or right-click a live process → Manage → CPU scheduling | Inspect and edit priority, efficiency mode and CPU affinity |
| E in CPU scheduling | Stage an efficiency mode change |
| 1–5, arrow keys and Space in CPU scheduling | Pick a priority class, move between logical processors and toggle a processor |
| Ctrl+Enter in CPU scheduling | Review changes, then press again to apply |
| F5 in CPU scheduling | Discard edits and reload the current settings |
| Esc in either panel | Return to the table |
| Ctrl+N or right-click a live process → Inspect → Network | Inspect the process’s TCP connections, listeners and UDP endpoints |
| Left, Right or 1–4 in Network | Switch between All, Connections, Listening and UDP |
| Up, Down, Page Up, Page Down, Home, End or mouse wheel in Network | Select an endpoint |
| Space or F5 in Network | Pause or resume automatic checks, or take one fresh snapshot with F5 |
| Ctrl+C in Network | Copy the selected protocol, local address, peer and state, separated by tabs |
| Esc or Ctrl+N in Network | Return to the live list |
| Ctrl+S or … → Go to → Services | Inspect running, stopped and transitional Windows services |
| Right-click a live process → Inspect → Hosted services | Open Services filtered to the selected PID |
| Ctrl+B or … → Go to → Startup apps | Inspect classic sign-in entries for your account and all users |
| Ctrl+F in Services or Startup apps | Search this view without changing the live process search |
| Down, Up, Home, End, Page Up or Page Down | Navigate the results. Down moves from search into the results |
| Left or Right in the results | Change the status or account filter |
| Enter in Services | Verify the selected service host and show it in Tree |
| Enter on a Startup folder item | Select that item in File Explorer |
| Ctrl+Shift+C in either view | Copy the selected entry as tab-separated text |
| Space in the Services results | Pause or resume automatic checks |
| F5 in either view | Refresh the current list, even when automatic service checks are paused |
| Esc in either view | Clear this search, then return to the process list |
| Ctrl+Shift+B on the live list | Compare memory usage against a baseline and sort by private memory growth |
| Ctrl+Shift+R on the live list | Show start times and ages, newest processes first |
| Right-click a live column heading, Ctrl+Shift+L or … → Choose columns | Toggle a metric, choose a layout or restore the defaults |
| Ctrl+O, … → Find file users or drop one file onto the live list | Check which apps are using a file |
| F5 in File users | Check the same file again |
| Up, Down, Page Up, Page Down, Home or End in File users | Navigate the results |
| Enter or click a live result | Show that process in Tree |
| Esc in File users | Restore the previous view, selection and search |
| Click the CPU trace above the live list | Inspect that moment in CPU history |
| Ctrl+Shift+I or … → Top processes | Show top CPU users from the latest process scan. Press M for largest working sets or C to switch back |
| Ctrl+I, History or … → Go to → CPU history | Open the highest recent CPU reading |
| Left and Right in CPU history | Step through readings |
| Home or End in CPU history | Jump to the peak or follow the latest reading |
| 1–5 or Show in tree | Reveal a ranked process in Tree if it is still running |
| Esc or Ctrl+I in CPU history | Return to the live process list |
| Ctrl+M, the CPU value or the memory graph | Open System monitor |
| Ctrl+Shift+U or … → Go to → Memory usage | Compare physical RAM with system commit. Repeat to return to the Performance overview |
| Ctrl+G | Open logical processor charts from the list or switch between charts and overview |
| Space in the processor grid or right-click → Group by physical core | Switch between logical CPU and physical core charts without restarting the history |
| Right-click inside System monitor | Change chart mode or toggle kernel time in the processor view |
| Click a CPU chart or use Left and Right in the grid | Follow a particular logical CPU or physical core |
| Home or click the selected grid tile again | Follow the busiest processor |
| Double-click a CPU tile, Enter or right-click → Expand chart | Open a larger chart for one logical CPU or physical core |
| Click a point or use Up / Down in an expanded chart | Inspect an earlier / later reading |
| Left / Right or Previous / Next in an expanded chart | Compare another CPU or core at the same time |
| End or Live in an expanded chart | Resume showing the latest values |
| Esc, Enter or All charts in an expanded chart | Return to the grid with the same selection |
| Ctrl+M or Esc in System monitor | Return to the process list |
| Ctrl+H or … → Go to → Recent exits | Review processes that disappeared during the last minute |
| Ctrl+C or Ctrl+Shift+C in Recent exits | Copy the selected exit summary or its PID |
| Ctrl+H or Esc in Recent exits | Restore the live view, search, selection and details |
| … → Use system theme | Resume following Windows theme changes |
| Ctrl+Tab or Ctrl+Shift+Tab | Cycle through List, Tree and Apps |
| Left or Right on a row | Collapse or expand a branch, or move to its parent or first child |
| Space or click the triangle | Toggle a branch |
| Ctrl+F or Alt+F | Focus search and select its contents |
| Ctrl+Shift+A or … → Resource alerts | Choose CPU and RAM thresholds, show matches or turn alerts off |
| Ctrl+K or the funnel in search | Choose a quick filter or search file information |
| Type in search | Find a name, PID or combination of resource filters |
| Down or Enter in search | Select the first match and focus the table |
| F3 / Shift+F3 | Move to the next / previous visible match, wrapping at either end |
| Enter on a row or double-click | Inspect a process or expand and collapse an application group |
| Right-click a process or press Shift+F10 on the selected row | Open the process menu |
| Ctrl+T on a process | Clear search and show that process in Tree |
| Ctrl+Up on a process | Clear search and select its verified parent in Tree |
| Ctrl+Enter on a process | Watch that process in a compact window |
| Ctrl+Shift+Enter | Watch the one to eight processes pinned in this session |
| Esc in Watch or the Processes arrow | Return to the previous list and window layout |
| Ctrl+L on a process | Open File Explorer and select the executable |
| Ctrl+C on a process | Copy the executable path, even with Details closed |
| Ctrl+Shift+C on a process | Copy the numeric process ID |
| Escape in the list or × in search | Clear the filter and return to search |
| Click a column heading | Sort, click again to reverse. Sorting also releases frozen order |
| Ctrl+1 through Ctrl+6 | Sort by the corresponding column in its original order. Ctrl+6 sorts by peak CPU |
| Ctrl+E or … → Export table as CSV | Save the current List, Tree, Apps or Recent exits table |
| Pause on the process table or Recent exits | Toggle Pause list and return to the previous refresh setting |
| F5 or … → Refresh now | Request a fresh table sample without changing the refresh setting |
| … → Freeze order | Update readings in place, remove exited processes and append new arrivals |
| … → Always on top | Keep the window above other windows while it is open |
| … → Minimize to tray | Show the CPU and memory meter when minimized for this session |
| Click the tray icon or press Enter with it selected | Restore Pulse |
| Right-click the tray icon | Restore Pulse or exit |
| Delete on a selected row | Confirm ending only that process. No is the default |
| Right-click a parent → End process tree… | Review the parent and its descendants. Cancel is the default |

**Manage → Windows** opens the Windows page filtered to the selected process. Right-click a window and choose **Close window** or press **Ctrl+W**. Check the title, executable and PID in the confirmation. **Cancel** is the default. Save your work first. Pulse sends a normal close request to the selected window. The application can prompt, refuse, close other documents or exit. Pulse never escalates a failed request to termination.

**End process** can discard unsaved work. Pulse checks the selected PID and creation time, rejects itself and critical or unverifiable targets, and uses the verified handle for termination. Pulse may lack access to elevated or protected processes. It does not request administrator rights.

**End process tree…** appears when the selected process has a known child. Review the process count, names, PIDs and parent links before confirming. The list includes descendants hidden by search or collapsed branches. **Save your work first.** Windows can end these processes without giving them a chance to save. For a normal shutdown, try **Close window** first.

Pulse checks every member again before acting. If the selection or family changed, a process is critical, or Pulse cannot verify access, identity or sign-in, it cancels the entire request. In Manual mode, press **F5** for a fresh snapshot if the action is unavailable or to update the table after an action.

## Running a new task

Press **Ctrl+R** on any main page or choose **… → Run new task**. Enter a Windows tool name like `notepad` or browse to an `.exe` file. Pulse accepts quoted or unquoted full paths. It looks up short names only in the Windows system and Windows directories. Choose **Browse** for other applications.

Put options and files in **Arguments**. For example, enter `notepad` under **Program** and `"C:\My notes\Project plan.txt"` under **Arguments**. Set **Start in** to an absolute folder path or leave it empty to use the program folder. Pulse hands the argument text to the executable directly. The program determines how to interpret it. Avoid putting secrets in arguments because other tools can read process command lines.

Press **Enter** or choose **Run**. Pulse starts the program with its current permissions. It never requests elevation. **Select the new process in Pulse** clears the current process filter and reveals the matching instance in List, Tree or Apps. Clear this checkbox to stay on your current page. If a program exits quickly or hands off to an existing instance, Pulse may find no live match.

**Esc** cancels before submission. After you request a launch, **Dismiss** closes the dialog while the request continues. Pulse keeps no launch history. Windows and the launched application may keep their own records.

## Finding a window by title

Open **Windows** in the sidebar or press **Ctrl+J**. Type part of a document title, an executable name or a PID. Combine words to narrow the results. For example, `budget excel` looks for both words across the window title, executable and PID. Each titled window gets its own row, even when several share a process. Select **Minimized** to find a hidden document or **Not responding** to isolate a stalled window.

To start from a process, right-click an individual process and choose **Manage → Windows** or press **Ctrl+Shift+W**. The filter uses its PID and creation time, so a restarted app cannot inherit it. Click the process label at the top or choose **… → Clear process filter** to see all windows again. The selected row’s CPU and working set belong to the entire process and can be shared by several windows.

Double-click a row or press **Enter** to switch to it. Windows can deny a focus request. If that happens, check the taskbar. For a stalled window, use **Show in tree** or **Ctrl+T** to select the owning process, then **Ctrl+W** to inspect its threads. Closing or ending the process can affect all its windows.

Use **Ctrl+F** to return to search and **Down** to focus the results. With the results focused, **Left / Right** switch categories and **Page Up / Page Down** move through results. **Esc** clears a search, then returns to the previous process view.

Pulse checks visible, titled top-level windows about every three seconds while this page is open. It excludes its own windows, cloaked windows and most tool palettes. A dash in the Process column means the process snapshot has no verified name yet. Pulse checks the window handle, thread, PID and process creation time before acting. If the selected window disappears during a refresh, select another explicitly. Window titles stay in memory and the page drops the list when you leave it, minimize Pulse or lock Windows.

## Investigating a frozen window

1. Choose **Not responding**. Pulse checks visible windows at the process refresh interval. Windows can take several seconds to classify a stalled window.
2. Select the affected process and choose **Inspect threads** in the status bar. You can also use **Inspect → Threads and waits** or press **Ctrl+W**. In Apps or Tree, select an individual process.
3. Check the first few rows. Pulse puts detected cycles and unresponsive window threads first, then prioritizes waits with a known dependency. The table shows thread IDs, names or resources when available, base priorities, lifetime CPU times and wait states.
4. Select a row to read the chain below the table. For example, **Thread 42 → Mutex → Thread 57** means thread 42 is waiting for a lock owned by thread 57. A thread in another process includes the PID. **Space** filters to waiting threads. Use **Left** and **Right** for longer chains.
5. Press **F5** to check again. A brief wait is normal. If a cycle or the same dependency persists, investigate the owning application before considering any action that could lose work.

This view is a read-only snapshot. **No wait found** means Windows did not report a supported wait. A thread doing CPU work can still block a window. Some waits have no identified owner. Missing access, protected processes and threads exiting during inspection can leave partial results. The page shows how many threads were checked. It inspects at most 256 threads and stops starting new queries after three seconds. A Windows call already in progress may take longer.

## Reading GPU activity

Open **… → Go to → GPU monitor**. The chart tracks the busiest engine at each reading over the last minute. For example, 40% on 3D and 25% on Copy gives a headline of 40%. Engines can work in parallel. The two memory bars compare resident bytes with the dedicated and shared capacities reported by the driver. Shared memory comes from system RAM.

The engine numbers are local to the selected adapter. A generic **Engine** label means the driver did not supply a more specific name. A dash means Pulse has no valid reading, including during the first sample after resuming. Use **F5** after a driver change or attaching an external GPU. For a single process, right-click its row and choose **Inspect → GPU activity**. The header shows the PID and name. The chart and engine bars now represent that process on the selected adapter. Use Left and Right to switch adapters, or **F5** to rescan. Per-process memory is the committed amount compared with the adapter’s capacity. The adapter overview reports resident memory. Allocations can be shared, so the two views need not add up.

Windows may have no counters for apps without a graphics context. Permission failures and exited processes stop sampling. A refresh checks the original PID and start time again. Returning to the table stops GPU queries.

## Comparing app usage over time

Open **… → Go to → App history** or press **Ctrl+Shift+H** in the process list. To investigate memory growth, choose **Reset**, repeat the action you suspect, then select **Private Δ**. The detail strip shows the first and latest private memory readings. A larger value can reflect additional processes in the group. It doesn't establish a leak.

| Column | What it measures |
| --- | --- |
| CPU time | Combined processor time between consecutive observations of each process, in minutes, seconds and milliseconds. Parallel threads can accumulate more time than the clock on the wall. |
| Private Δ | Change in combined private committed memory since the executable first appeared. Shown only for live groups with both readings. |
| Peak RAM | Largest sampled sum of working sets for the group. Shared pages may count more than once. |
| Live / seen | Current process count and total instances observed since recording began, including those present at the start. Sorts by total seen. |

Select a numeric heading to rank the largest values first. Use **Ctrl+F** to search and **Down** to focus the table. Use **Left** and **Right** to change the ranking, and **Page Up** or **Page Down** to move through results. Select a row to follow it as the rankings change. **Enter** or the row chevron opens List with an exact executable filter. Exited groups keep their last-seen time and totals until cleared.

Grouping uses the executable name across folders and sessions, ignoring case. Internally, CPU accounting also checks the PID and creation time. Processes without verified creation times are skipped. The first reading establishes a baseline. A dash means no valid measurement. Short-lived processes and work before the first or after the final observation can be missed. Compact monitors suspend process sampling. Pulse skips CPU deltas across interrupted sampling and gaps of eight seconds or more.

Recording is off at launch. Switching pages keeps the recording active. **Esc** clears a search first and then restores the previous process list. **Reset** starts fresh and **Stop & clear** discards the totals and ends recording. Minimizing or locking clears the data. A fresh recording starts on restore only if App history was open. Pulse keeps up to 1,024 executable names in memory and shows a notice if the limit is reached.

## Comparing Windows sessions

Press **Ctrl+U** or select **… → Go to → Users**. The table shows each session's account, connection state, process count, CPU and total working set. The same account can appear more than once. Windows groups processes by session ID. This can include processes running under a different account in that session. Session 0 contains system services.

Select a session to see the processes with the highest measured CPU usage and largest working set. Click either process to locate it in Tree. **Enter** or the arrow at the right of a session opens List with a `session:` filter. **Esc** returns to the previous table, selection and search.

Working set totals can count shared pages more than once. **≥** marks a partial CPU reading when some processes lack a previous sample. A dash means no reading. Processes without session IDs are excluded and counted in the footer. If Windows withholds a name, you can still inspect the session by ID.

## Inspecting an executable

Press **Alt+Enter** on a process to open **File information**. Pulse checks the file currently at the executable path. The file may have changed since launch. The signer beside **Verified** comes from the signing certificate. The author supplies the company, description and version fields separately.

Pulse checks the embedded signature first. If none is present, it checks the first matching local Windows SHA-256 catalog. A failed embedded signature stays visible. Legacy catalogs and revocation checks are outside this check. A trusted signature alone cannot establish that an app is safe. Press **F5** to check again.

Select **Security** or press **Ctrl+2** to check the running process and the executable on disk. **Ctrl+1** returns to **File details**.

- **Elevated** shows whether Windows gave the process an elevated token. **Integrity level** shows the Windows integrity label. Medium is common for desktop apps. Neither field is a safety verdict.
- **AppContainer** indicates whether Windows runs the process in AppContainer isolation. **UI access** shows whether its token has the special UIAccess permission. **Unavailable** means Pulse could not read a field.
- **File hash** identifies the bytes currently at the process path. Click **Copy hash** or use **Ctrl+Shift+C** to compare all 64 hexadecimal characters with a trusted SHA-256 value for that build. The full-file hash differs from the digest used by the Windows catalog check. A matching hash by itself does not establish safety.

Security runs on demand. Pulse first verifies PID and creation time, then uses the same open file for the signature check and the full-file hash. Large files can take longer. The results stay in the current inspector until you refresh or leave it. Press **F5** on Security to repeat the checks. The executable on disk may differ from the image originally launched.

Choose **Command line** or press **Ctrl+J** to read the selected process's arguments. The process can change its own command line. Protected processes may deny access. Select text and use **Ctrl+C** to copy it. Arguments can include sensitive information. Pulse only requests this text when you reveal it and discards the view when you hide it, refresh, minimize, lock Windows or close the panel. Anything you copy can remain in the Windows clipboard.

## Temporarily suspending a process

Right-click a process and choose **Manage → Suspend process**. Check the name and PID before confirming. A suspended process stops doing work but can still hold locks, files and memory. Other apps may stop responding while they wait for it.

Pulse marks processes it suspended with an amber pause symbol. Right-click the row and choose **Manage → Resume process**. If the row is filtered out, open **… → Resume all suspended**. Closing this instance of Pulse releases its suspensions. A suspension held by a different tool or Pulse instance remains in effect.

Pulse restricts suspension to the current sign-in session. It checks creation time and critical status and refuses to suspend itself. The action requires Windows 11 process state change support and can fail if Windows denies access.

## Changing CPU scheduling

Right-click a process and choose **Manage → CPU scheduling**. Priority determines how Windows schedules competing work. Affinity limits which logical processors a process can use. Selecting fewer CPUs can slow an app down. High priority can make other apps less responsive.

Choose **Efficiency mode** or press **E** to stage Low priority and EcoQoS together. This can help background work use less power and can make that process slower. Turning off an applied efficiency mode stages Normal priority and returns execution speed to Windows. If you want another priority, select it before applying. **EcoQoS · Custom** means the process uses EcoQoS with a priority other than Low. Pulse preserves the separate timer-resolution policy.

Choose the priority and processors, then select **Review**. Check the process name, PID and proposed changes before selecting **Apply**. Editing again cancels review. **Reload** discards your edits. Pulse makes no persistent rules for future launches.

Pulse checks process identity, critical status and existing settings again before writing. It refuses to modify itself, protected or unverifiable targets and real-time processes. Windows can deny a change. Pulse verifies the result and tries to restore the previous affinity if the priority change fails. On systems with multiple processor groups or no readable affinity mask, the affinity grid is unavailable. Pulse disables the efficiency control if Windows cannot report the existing power policy.

## Checking a process’s network activity

Right-click a process and choose **Inspect → Network**, or select it and press **Ctrl+N**. In Apps, expand a group and choose an individual process first. Click a row to see the full local and remote addresses below the table. Use **Listening** to see which TCP ports are accepting connections. **Connections** includes established and transitional TCP states. **UDP** shows local bindings. Windows does not provide a UDP peer in this table.

Pulse reads numeric IPv4 and IPv6 endpoints from Windows. It sends no probes, performs no DNS lookups, and stores no connection history. The view reports socket state. It cannot tell you how many bytes crossed a connection. A listener bound to all interfaces can still be blocked by a firewall. Short-lived connections can disappear between checks.

The page refreshes about every two seconds. Press **Space** to hold a snapshot and **F5** for a single update, even while paused. The frozen snapshot can outlive the process. Closing the page discards its rows. If Pulse cannot verify the process or read any table, live checks stop until you retry. A partial result names the unavailable tables in the footer.

While Network is open, the hidden process list samples every five seconds. Returning restores the chosen refresh setting, requests a fresh process snapshot and restores the search and selection if the process is still present. Minimizing Pulse or locking Windows suspends both samplers.

## Finding a service and its host

Press **Ctrl+S** or choose **… → Go to → Services**. Search by display name, internal service name, state, or an exact PID. For example, enter `RpcSs` to find Remote Procedure Call. Choose **Running**, **Stopped** or **Other** to narrow the results. The counts reflect the current search. Other includes paused services and state transitions.

Select a running service and press **Enter** or click **Show process**. Pulse checks the service's current PID and verifies that the same process instance survives a fresh process scan. A successful jump clears the live filter and selects the host in Tree. To see which services share that process, right-click the host and choose **Inspect → Hosted services**. This command applies an editable PID filter.

The list refreshes about every five seconds while open. Pause it for inspection or press **F5** for an immediate snapshot. Windows can omit services the current account cannot query. The list excludes drivers. Monitoring is read-only and requires no elevation. Shared hosts can run several services, so their CPU and memory figures belong to the entire process.

## Managing startup apps

Press **Ctrl+B** or choose **… → Go to → Startup apps**. Filter by **My account** or **All users**. Search by name, source, or part of the command or path. The selected row shows the stored command or Startup folder path. **Copy** includes its full value, which can contain private arguments. Pulse never executes these command strings.

Click **Settings ↗** to check or change [Windows startup switches](https://support.microsoft.com/en-gb/windows/experience/startup-boot/configure-startup-applications-in-windows). For a Startup folder item, choose **Show in folder** to select it in Explorer. Press **F5** after making changes. The list shows registrations. A disabled entry can remain registered. Pulse leaves the switches, files and registry values untouched.

This view covers the current account and machine [Run keys](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys), including the machine's 32-bit view, plus the two local Startup folders. It skips RunOnce, scheduled tasks, drivers, packaged-app declarations and remote Startup folders. The [StartupTask API](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask) only exposes tasks for the calling package. Windows Settings may therefore show additional items.

Both views keep the process search and selection separate. Press **Esc** with an empty search to return without following a service. Pulse restores the previous view, selection if still available and refresh rate. While either page is open the hidden process list samples every five seconds. Minimizing Pulse or locking the desktop suspends monitoring.

## Finding a process that keeps growing

1. On the live process table, press **Ctrl+Shift+B** or right-click a column heading and choose **Compare memory**. Pulse takes the latest sample as a baseline for every process, including those outside the current search. The footer shows the baseline time.
2. Repeat the work that caused the slowdown. The largest increases in private commit rise to the top. Click **RAM Δ** to sort by change in working set instead. Press **F5** for an immediate reading.
3. Right-click a heading and choose **Reset memory baseline** to start a fresh comparison. Choose **Default columns** to finish.

| Column | Meaning |
| --- | --- |
| **RAM Δ** | Change in the working set, including shared pages currently resident in physical memory |
| **Private Δ** | Change in committed memory private to the process, including pages that may be outside its working set |
| **New** | This process instance was absent from the baseline. A restarted process counts as new even if it reused a PID. |
| **—** | Missing reading, unknown creation time or an Apps summary. Expand a group to compare individual processes. |

Positive changes appear in amber and decreases in teal. The signs remain visible without color. A growing working set can come from shared or cached pages. Repeated private growth can help identify a process worth investigating, but a single increase cannot establish a leak.

You can also turn on **Working set change** or **Private commit change** individually. The first change column captures the baseline. Changing the search, reselecting the layout, switching pages and pausing sampling preserve it. After a pause, the comparison includes the net change while Pulse was away. Hiding both change columns releases it. The comparison lasts only for this Pulse session.

### Watching for changes

Choose **Ctrl+K → Private memory growth** before repeating the task you want to investigate. Pulse sets a baseline if needed, then shows processes whose private commit has grown by at least 10 MiB. Edit the threshold in search. **RAM growth** applies the same threshold to working set. **New since baseline** finds live process instances absent from the baseline. Unlike `age<5m`, this uses a fixed starting point.

For a custom threshold, type a change filter directly. If there is no baseline, press **Enter** in search or **Ctrl+Shift+B** to set one. Typing alone leaves the layout unchanged. The presets show the relevant change column and reuse any active baseline. No matches immediately after capture is normal for a growth filter.

**Esc** clears the search and keeps the baseline. **Reset memory baseline** keeps the filter and immediately evaluates it against the new readings. Hiding both change columns ends comparison. If a change filter remains in search, Pulse explains how to start again.

## Choosing process columns

To see what just launched, press **Ctrl+Shift+R** or right-click a live heading and choose **Newest first**. The layout adds **Started** (local date and time) and **Age** alongside name, PID, CPU and working set. It releases Freeze order and sorts by creation time, even when two rows show the same second. Pinned processes keep priority. Tree keeps families together and Apps keeps its groups. Expand a group to see individual start times and ages.

To narrow the results without changing columns, use **Ctrl+K → Started in last 5 min**. Combine the two shortcuts to watch recent launches in order.

Right-click a heading and choose **I/O layout** to find processes moving the most data. Click **Write I/O** or **Read I/O** to put the busiest processes first. The preset keeps process name, PID, CPU and working set. Choose **Default columns** to bring back Threads and Peak CPU. Choosing any preset resets the column order.

You can also toggle individual columns. **Handles** counts open handles, **Private commit** shows committed private memory in MiB, and **CPU time** adds user and kernel time across threads for the lifetime of the process. Process name stays in the table. Drag headings to reorder them and scroll horizontally if the table is wider than the window. Hiding the active sort column switches to ascending process name and releases Freeze order.

List, Tree and Apps share the layout for this session. Recent exits uses its own columns and restores the live layout when you return.

Read and write rates are changes in [Windows process I/O counters](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-io_counters) divided by actual time between scans. File, network and device activity can all contribute. Use **Every 1 s** to see short bursts. A dash means Pulse needs two valid samples for the same process, or Windows could not provide that reading. **0 B/s** means a valid interval with no measured throughput.

## Saving a process table

Filter the table, choose the columns you need, then press **Ctrl+E** or choose **… → Export table as CSV**. Check the row count in the Save dialog and choose a destination. Pulse suggests a timestamped filename. Cancel leaves the destination untouched.

The export captures the table when you invoke the command. Even if the table refreshes while you choose a file, the saved rows and measurements stay fixed. The file includes all rows you can scroll to. Filters, sorting, pins, collapsed branches and column order determine which rows and columns appear and in what order. **Manual** exports the held readings. Press **F5** first for a fresh sample.

| View | What to expect |
| --- | --- |
| List | One row for each process in the filtered list |
| Tree | Includes visible ancestors for context. Depth starts at zero. Expand a branch to include its children. |
| Apps | Row type identifies each Group or Process. Group totals include all members. Avoid summing a group together with its members. |
| Recent exits | Last seen is the number of seconds before export that Pulse last observed the process. |

The file uses UTF-8 with a byte order mark, commas and Windows line endings. Column headings specify units. CPU is expressed in percentage points, memory in bytes and I/O in bytes per second. Blank cells mean unavailable readings. **New** means the process was absent at the memory baseline.

Check the file before sharing it. Process names and PIDs can identify running software. Pulse leaves out executable paths, command lines, account names, window titles, search text and visual badges. The exporter quotes process names and prefixes formula-like names with an apostrophe to reduce the risk of spreadsheet programs treating them as formulas.

## Finding applications that use a file

If Windows says a file is in use, press **Ctrl+O**, choose **… → Find file users**, or drag one file onto Pulse. You can also run `./dist/Pulse.exe --file "C:\Work\report.pdf"`. The file picker accepts files opened with exclusive sharing. Folders and multiple selections are unsupported.

Pulse asks [Windows Restart Manager](https://learn.microsoft.com/en-us/windows/win32/api/restartmanager/nf-restartmanager-rmgetlist) about the selected path. Results are a snapshot. An application can release a file and keep running. Press **F5** to check again or **Ctrl+O** to choose another file. Windows can miss file users, and an open file does not necessarily block a rename or deletion. A failed check is displayed separately from an empty result.

The lookup is read-only. Pulse never asks Restart Manager to shut down or restart anything. **Show in tree** is available only when the PID and creation time still match a fresh live process. This action clears the live search. Press **Esc** instead to return to the original search and selection. The lookup has no background polling and Pulse does not maintain a recent-files list.

## Keeping processes in sight

Right-click a live process and select **Pin process**, or select it in the table and press **Ctrl+P**. The **Pinned** sidebar entry shows how many are still running. In List, pinned processes come first and follow the current sort within their section. Tree keeps the parent chain intact. Apps marks a group when it contains a pinned process. Expand the group to pin an individual member.

Choose **Pinned** in the sidebar to focus on those processes, or use **Ctrl+K → Pinned processes**. Combine the filter with a threshold such as `is:pinned cpu>=1%`. Choose **All processes** to clear the filter. To unpin a process, press **Ctrl+P** again or right-click and choose **Remove pin**.

Pins are held only in this Pulse session. They use both PID and creation time, disappear when the process leaves a successful snapshot, and never transfer to a restarted app. Processes with an unknown start time cannot be pinned. In **Recent exits**, `is:pinned` finds processes that were pinned at their last observation, subject to the same 60-second history limit.

## Investigating a CPU spike

Click a spike in the small CPU trace above the live list, or press **Ctrl+I** to go straight to the highest system reading in the last minute. Select a point on the larger chart to see up to five processes ranked by their CPU usage. The chart and ranking cover all processes regardless of the live search. The working set and PID are from the selected sample.

Ticks below the chart mark full process scans. The table shows each process's average CPU share over the interval ending at the tick. In Auto mode, the system graph can include shorter readings between full scans. These points are labeled **System reading only**. Use **Left** and **Right** to compare surrounding samples. A busy process during a long scan interval may have been idle during a shorter spike. Short-lived processes, inaccessible counters and work between scans can also leave part of the load unexplained.

Pulse keeps collecting while you review a sample. **Peak** selects the highest reading currently shown. **Live** follows new samples. When the selected reading ages out, the view returns to Live. Press **Esc** to restore the previous search, mode and selection if that instance is still present. **Show in tree** clears the search and jumps to a process only if both its PID and creation time match the current snapshot.

The timeline stays in memory for up to 60 seconds. Choose **… → Clear chart history** to clear the CPU and memory graphs and their process rankings. This leaves the separate Peak CPU column and Recent exits log intact. Minimizing, locking, switching to a compact monitor or a failed process scan also resets the timeline.

## Investigating a process that disappeared

Press **Ctrl+H** or choose **… → Go to → Recent exits**. The table shows up to 256 recently departed processes, newest observation first. **Last seen** is the age of the final sample that contained the process. The exact exit time and reason are unknown. Working set and CPU are the last sampled values. Peak CPU is the highest measured CPU share in the minute ending at that last observation. A process seen only once may have no CPU reading.

Select an exit to see its **Age at last sighting** in the status bar. This age stays fixed while **Last seen** advances. Choose **Ctrl+K → Age under 30 sec** to find processes that were young when last sampled. They may have kept running until the next scan. Pulse can miss a process that starts and exits entirely between scans.

Sort any column, search by name or PID, or try `peak>=5%` to investigate a spike. Filters compare the retained readings. The three filters that depend on a memory baseline are available only in the live process table. The graphs above the table still show current system totals. Select a row and press **Ctrl+C** for a text summary or **Ctrl+Shift+C** for the PID. Historical rows are read-only and cannot control a process, even if Windows reuses its PID.

**Esc** clears a nonempty search first. Press it again or press **Ctrl+H** to return. The live list keeps sampling while you review exits. Pulse restores the earlier selection only if the same process instance or group is still visible.

Records stay in memory for up to 60 seconds from the last sighting. Choose **… → Clear exit history** in Recent exits to remove them sooner. Minimizing, locking, switching to a compact monitor, a failed scan or an eight-second sampling gap clears history. Tracking requires native snapshots and a known process creation time. Pulse skips gaps and compatibility samples and drops a record if the same instance reappears.

Pulse infers exits by comparing snapshots. It can miss processes that start and exit between scans. Use **Every 1 s** for the best available coverage. A process may disappear between scans even while the list is filtered. The filter only changes which rows you see.

## Finding resource usage

Open the funnel menu with **Ctrl+K**. Choose a preset to replace the current search, then edit its value or add another condition. Each new sample updates the results. **Esc** clears the search.

| Search | Matches |
| --- | --- |
| `is:pinned` | Processes pinned in this session |
| `is:alert` | Processes meeting either configured resource limit in the current snapshot |
| `is:hung` | Processes with a visible window that Windows reports as unresponsive |
| `age<5m` | Processes that started less than five minutes before the sample |
| `age>=1h cpu>=2%` | Processes at least an hour old using at least 2% CPU |
| `cpu>=2%` | Processes using at least 2% of total CPU capacity |
| `peak>=5% cpu<1%` | Processes that spiked in the past minute and are quiet now |
| `browser mem>500MiB` | Names containing “browser” with a working set above 500 MiB |
| `private>=1.5GiB` | Processes with at least 1.5 GiB of private committed memory |
| `privatedelta>=10MiB` | Live processes that gained at least 10 MiB of private commit since the baseline |
| `ramdelta<=-512KiB` | Live processes whose working set shrank by at least 512 KiB |
| `browser privatedelta>0 ramdelta<0` | Matching browser processes with growing private commit and a shrinking working set |
| `is:new mem>=100MiB` | Processes absent from the baseline that now use at least 100 MiB of working set |
| `threads>=50 handles>1000` | Processes meeting both count thresholds |
| `exe:my app.exe` | Exact executable name, including spaces. Use this filter on its own. |
| `company:microsoft` | Live processes whose file lists a company containing “Microsoft” |
| `desc:windows explorer` | Live processes whose file description contains “Windows Explorer” |
| `path:\program files\` | Live processes with this folder in their executable path |
| `pid:1234` | The exact process ID, excluding IDs such as 12340 |
| `parent:1234 session:1` | Processes in session 1 reporting parent PID 1234 |

**File searches** use the whole text after the prefix, including spaces, as one case-insensitive substring. Use each on its own. Results appear in batches. Wait for **Searching process files…** to finish before exporting a complete list. Windows can deny access to some processes. Company and description searches skip files outside fixed local drives and files that lack the requested field. Path search reads the process path without opening that file. These filters are unavailable in Recent exits.

For numeric filters, use `:` for equality and `>`, `>=`, `<` or `<=` for comparisons. Keep each condition together without spaces. Separate conditions with spaces to require all of them. Names and units are case-insensitive. Age accepts whole seconds by default or a single suffix (`s`, `m`, `h`, `d`). It uses the system clock at the last sample, so changing the clock can affect the result. Memory defaults to MiB and also accepts B, KiB and GiB. Only change thresholds accept a leading plus or minus sign. New processes have no numeric change until you reset the baseline. CPU and memory accept up to three decimal places. Filters compare the original counters before display rounding. Missing readings never satisfy a comparison, including equality to zero.

Plain text keeps its original substring behavior, including spaces in a name and partial PID digits. With a comparison present, ordinary words each match part of the executable name. In Tree and Apps, filters test individual processes and retain the ancestor or group rows needed for context. If a selected row drops out of the results, its actions become unavailable. It stays deselected if it returns.

### Following a process

Use **F3** or **Shift+F3** to step through matches in List, Tree, Apps and Recent exits. With no search active, either shortcut focuses search. With a query, Pulse selects the next or previous result and focuses the table. The search stays in place. Press **Enter** on a live process to open Details.

Tree and Apps skip group headings and ancestors that only provide context. A matching parent is still a result. Folded branches stay folded. If every match is hidden, expand a branch to reach it.

Right-click a process and choose **Show in tree** to reveal it with its ancestors, even inside a previously folded branch. **Go to parent** selects the live parent in Tree. Both clear the search. Use Left and Right to navigate from there.

Windows can recycle process IDs. The `parent:` rule compares the reported number, which can refer to an exited process. **Go to parent** requires a matching live PID with a known creation time strictly earlier than the child’s. Pulse rechecks the parent identity when the menu closes.

## Monitoring a process family

Select a live process and press **Ctrl+Shift+T**, or right-click it and choose **Family usage**. For a browser or development tool with several workers, start from its parent process. The count includes the original process, labeled **ROOT**. Search filters, collapsed branches and application groups do not limit membership. New descendants join as Pulse observes them.

Select one of the four totals or a numeric column heading to rank the members from highest to lowest. The small graphs show up to 60 seconds of readings since opening the view. Each graph scales independently. Use the arrow keys, Page Up / Page Down, Home / End or mouse wheel to move through the list. The footer identifies the selected member and its parent. **Enter**, a double-click or **Show in tree** reveals the selected member in the main process tree.

**Close ×** or **Esc** restores the original process view, filter and selection when available. The collapsible sidebar stays available throughout. **F5** requests a fresh reading. If you enter from Manual, the monitor uses Auto while open and returns to Manual with the latest readings. For an older Manual snapshot, press **F5** in the table before opening the monitor.

| Reading | How to interpret it |
| --- | --- |
| CPU | Sum of current process percentages, using the same machine-wide scale as the process table |
| Working set | Combined resident memory. Pages shared between processes can count multiple times. |
| Read I/O and Write I/O | Combined transfer rates, including file, network and device activity. Allow two samples for a new rate. |
| ≥ | Only part of the total was available. Pulse leaves a gap in the corresponding graph. |
| — | No verified reading for that metric |

Pulse follows the original PID and creation time. It includes a child only when the reported parent is present and started earlier. A child of a missing intermediate parent cannot be linked. If the root exits, Pulse stops showing totals. A new process with the same PID cannot take its place.

## Inspecting a process

Choose **Details**, **Manage → Windows** or **End process** from the process menu. Close the details panel with its × or press Enter again on the selected process. A menu command is canceled if the selected process changes or disappears while the menu is open. An application group offers only expand or collapse. Select an individual member to inspect its file or manage its window.

**Details** shows the executable name, PID, reported parent PID, local start time and executable path. When available, it also shows the executable icon, description and company. Press **Alt+Enter** to check the signer. Five readouts show cumulative CPU time, private memory, handle count, session ID and age. **Open location** asks File Explorer to select that file. Path lookup runs on a worker and checks the process creation time. Windows can deny access to protected processes. If a file has moved or been replaced, Explorer shows what is currently at the reported path.

| Reading | Meaning |
| --- | --- |
| CPU time | Total processor time across all threads since launch, shown in hours, minutes, seconds and tenths. It can exceed elapsed time. |
| Private | Memory committed exclusively to the process, in MiB. Some of it can be paged out. The working set in the table also includes resident shared pages. |
| Handles | Number of open handles reported for the process |
| Session | Windows session ID |

These readings come from the existing process snapshot. A dash indicates a missing reading, including when the compatibility collector lacks that field.

## System monitor

Click the CPU value or memory graph above the process list, press **Ctrl+M** or choose **… → Go to → Performance**. The **Performance** page shows CPU load, memory usage and the peak of each reading over the displayed interval. The window keeps its size and position. Choose **… → Always on top** to keep it visible while you work.

To open directly in System monitor and skip the initial process scan, run `./dist/Pulse.exe --monitor` in PowerShell. A Windows shortcut can also pass `--monitor` after the executable path.

The overview reads aggregate Windows counters every second, even in the background. The graph window grows from five seconds to one minute. The CPU scale adjusts to 5%, 10%, 25%, 50% or 100% so small spikes stay visible. The memory scale stays at 100%. The bottom row shows physical memory in use, available and total. CPU needs two valid readings and is unavailable above 64 logical processors. A dash means a reading is unavailable.

### Memory usage

Click **Memory ›** on the Performance page or press **Ctrl+Shift+U** from a main page. For a small window without a process scan, run `./dist/Pulse.exe --memory`. Choose **Overview** or press the shortcut again to return to CPU and memory. The **Performance** sidebar entry also returns to the overview.

- **Physical RAM** shows bytes in use against total usable physical memory. **Available** includes pages Windows can reuse immediately.
- **Committed** shows system commit against the current commit limit. **Remaining** is the difference between the two. The limit can grow when Windows extends a paging file. A system can be close to that limit while RAM is still available.
- **Peak commit** is the highest commit since boot. It can exceed the current limit if the limit has fallen. **System cache** includes standby pages that also count as available. Avoid adding it to physical RAM in use. **Paged pool** and **Nonpaged pool** show kernel allocations. Taller windows also show system counts of processes, threads and handles.

Memory usage refreshes every two seconds. Press **F5** for an immediate reading. Each graph shows the percentage of its own limit at the time of each reading. The change below the large number compares bytes in use across the latest continuous stretch of the graph, up to 60 seconds. A missing reading or a gap of at least three seconds starts a new comparison. If a counter is unavailable, press **F5** to retry.

Pulse uses [GetPerformanceInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getperformanceinfo) only while viewing these charts. The worker converts [Windows page counts](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information) to bytes using the page size returned in the same reading.

### Disk and network

Press **Ctrl+Shift+M**, choose **… → Go to → Disk and network**, or click **Disk + net** in the monitor overview. Run `./dist/Pulse.exe --throughput` to skip process enumeration and start directly in this view. Click **Overview** or press **Ctrl+Shift+M** again to return to CPU and memory.

The two charts share a time range that starts at five seconds and grows to one minute. Each chart scales independently. Read and receive are teal, write and send are blue. The upper right shows the vertical scale. Both charts start in bytes per second with binary prefixes such as KiB and MiB.

Click **All disks**, right-click the disk panel or press **D**. Pick a physical disk to see its own readings, peaks and observed totals. The menu shows Windows disk numbers and any drive letters reported for each disk. A disk with several letters has one combined graph. **All physical disks** restores the aggregate.

Choose **Operations per second** in that menu to see read and write counts per second (IOPS). **Observed** then counts completed operations over valid intervals. A small **k** denotes thousands. To investigate a burst, mark a point, then switch between **Bytes per second** and **Operations per second**. High throughput with few operations suggests large transfers. Many operations with little throughput suggests small transfers. To check how long the transfers took, keep the same point selected and press **D**, then **R**.

**Response time** shows average milliseconds per completed read and write for each interval. A dash means no requests completed in that direction or Windows could not supply a valid reading. **Peak** marks the highest interval average. A taller window also shows **Mean**, the average across all requests in valid intervals since the view opened or reset. It continues to update when you pin a sample.

Pulse uses the [Windows average timer](https://learn.microsoft.com/en-us/windows/win32/wmisdk/timer-algorithm-counter-types) and its [counter frequency](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetcountertimebase). **All physical disks** divides the combined elapsed request time by the combined completion count. For example, nine reads at 1 ms and one at 11 ms give a 2 ms average. Read and write timings are independent. If a counter resets, Pulse leaves a gap for the affected direction.

Choose **Active time** with **D**, then **T**. The disk graph uses a fixed 0–100% scale. High active time with low throughput can be worth investigating. Pin the interval and check **Response time** and **Operations per second** to see how long requests took and how many finished.

With multiple disks, **Busiest** follows the highest active percentage at each sample. The footer names the drive for the live or pinned interval. If two drives tie, Pulse shows one of them. At zero activity there is no busiest drive. **All avg** gives each physical disk equal weight. Choose one disk to compare it with that same average. A system with one disk has a single trace.

Press **1** to pin the highest active time, or **2** for the highest all-disk average when available. Taller windows show the time of each peak. **3** and **4** still jump to the receive and send peaks.

Pulse computes active time from the change in [Windows physical disk idle time](https://learn.microsoft.com/en-us/previous-versions/aa394308%28v%3Dvs.85%29) and its matching timer. It limits the displayed percentage to 0–100%. The aggregate has a gap when the set of drives changes or a counter is missing or resets. A drive with valid readings keeps its individual history across changes to other drives.

Disk selection and measurement changes reuse the existing timeline. The selected time and network chart stay in place. **F5**, minimizing and locking Windows clear samples and preserve the device and unit choices. Leaving the page restores the defaults.

Pulse reads [physical disk counter arrays](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetrawcounterarrayw) in the existing one-second query. If Windows only supplies the combined byte counters, **All disks** still works and the other disk metrics may be unavailable. A missing disk or changed instance label starts a new baseline. Disk numbers and drive letters are Windows counter labels, so they cannot identify a device permanently.

Click **All adapters** above the network chart, right-click the network panel or press **A**. Pick an adapter by name or use its number in the menu. Switching adapters changes the network trace, peaks and observed totals while preserving the marked time and disk chart. Choose **All hardware adapters** to return to the combined view.

**Bits per second** changes the network chart to decimal rates such as Mbps. Disk rates and observed byte totals keep their original units. When one adapter is selected, the footer shows its latest [Windows link speed](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_if_row2). Separate down and up arrows indicate different receive and transmit speeds. This is the speed of the local connection. The graph shows actual traffic, which may be much lower.

The selected adapter and units survive **F5**, minimizing and locking Windows. Leaving the page restores the defaults. Pulse retains a disconnected adapter for a minute, or for as long as it remains selected. Its graph has a gap until it reconnects and supplies two fresh readings. After Pulse removes an inactive adapter, its observed totals start over if it returns.

To check what happened during a burst, click either chart. Both markers follow the selected sample as new readings arrive. The header shows its local time, and the four rate labels show the values for that interval. A missing reading stays blank on the graph and shows a dash in the legend. **↑** and **↓** step through samples. Click **Live** or press **End** to return to the newest reading. The marker clears when its sample leaves the graph.

Click a value to jump to its highest point in view. For the transfer and response charts, **1** selects read, **2** write, **3** receive and **4** send. Pulse selects the most recent occurrence of a tied peak. Make the window taller to see each **Peak** alongside the current or selected reading.

**Observed** shows bytes transferred, or operations in IOPS mode, during valid intervals since this view opened, including intervals that have scrolled off the graph. These totals continue to update while a sample is selected. They exclude gaps and reset on **F5**, leaving the view, minimizing or locking Windows. Compact windows hide totals to keep the charts readable.

Only active hardware interfaces contribute to the network total. Loopback, filter drivers and virtual interfaces are excluded, so virtual machines may show no active interface. Traffic on the selected interfaces includes every process. Use the process I/O columns for an individual process’s file, device and other transfers.

Pulse needs two valid readings for a rate. Dashes and gaps mark missing counters, resets or long sampling gaps. A change to the set of connected adapters starts a new combined baseline. Individual adapters that remain connected keep their own readings. If disk counters are disabled, the network graph can still work. Press **F5** to retry. Closing this view, minimizing Pulse or locking Windows stops the counter queries.

### Logical processors

Press **Ctrl+G** from the process list to see which logical CPUs are busy. From System monitor, click the CPU chart or the logical CPU count, or choose **… → Processor charts**. Run `./dist/Pulse.exe --processors` to open the grid without starting a process scan.

The top bar shows overall CPU usage. Each chart uses a fixed 0–100% scale. CPU numbers start at zero and run left to right across each row. At smaller sizes, the charts give more room to the traces by hiding some labels. Click a chart to follow it in the footer, or use **Left** and **Right**. Press **Home** or click that chart again to follow the busiest CPU.

Choose **Cores** in the switch above the grid to see one chart per physical core. Use **Space** with the chart focused or right-click and choose **Group by physical core** to switch modes. The grid keeps its history. Selecting a logical CPU and switching to Cores follows its physical core. Switch back to return to the same CPU. Selecting a new core starts with its lowest-numbered logical CPU when you return to the logical view.

The core reading is the average busy percentage of its hardware threads. For example, 80% and 10% on two threads give 45% on their shared core. A core with one thread keeps that thread’s value. The average describes thread occupancy. It cannot tell you how much additional work a core could handle. Missing readings leave gaps. Select a chart to see its CPU or core IDs and readings in the footer.

Pulse numbers cores from zero in order of their first logical CPU. It reads [processor relationships from Windows](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-system_logical_processor_information) when the charts open and rechecks them on **F5**, resume or a processor-count change. If it cannot verify a complete mapping, grouping is unavailable. The charts support a single Windows processor group of up to 64 logical CPUs. Wider windows show the processor name and socket count when available. The **Up** timer on the overview and processor charts shows [time since Windows started](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-gettickcount64).

Right-click and choose **Show kernel times** to see how much of each CPU's load comes from active kernel work. The amber line is included in the teal total. For example, 75% total and 20% kernel means 55% spent on user-mode work. Choose **Overview** or press **Ctrl+G** to return to CPU and memory. This discards the individual charts and stops the extra counter query.

### Inspecting one CPU or core

From the grid, double-click a tile or right-click it and choose **Expand chart**. **Enter** opens your selection. With no selection, it follows the busiest CPU at that moment and stays on it when the ranking changes. Use **Previous** and **Next** or the arrow keys to move between charts. **Space** switches between logical and physical views. **All charts**, **Enter** or **Esc** returns to the grid. **Home** clears your selection and returns to tracking the busiest tile.

Click the plot to mark a sample. The blue line and time identify the reading used by **Total** and **Kernel**. Use **Up** for an earlier reading and **Down** for a later one. Move between CPUs to compare the same instant across them. **Live** or **End** clears the marker. Monitoring continues while you inspect a reading and the marker expires as it leaves the one-minute history.

**Average** uses the duration of each complete, valid interval in the chart. **Peak** is the highest recorded total in the visible history. **Peak at** gives the local time of the latest matching peak. These summaries continue updating even when a time is marked. Gaps are omitted. The CPU percentage above the chart is always the current system reading.

### Returning to processes

The in-window charts update every second, except for the two-second Memory usage view. Pulse samples processes every five seconds in the background to keep CPU history, recent exits and active App history recordings current. Short-lived processes between samples can be missed. **Esc** or **Ctrl+M** restores the list and its filter. Direct launches with `--monitor`, `--processors`, `--memory` or `--throughput` open a standalone compact view and skip process enumeration until you switch to the list. Minimizing or locking Windows pauses monitoring and clears the history.

## Watching several processes

Pin individual processes with **Ctrl+P** or **Pin process** on the context menu. Press **Ctrl+Shift+Enter** or choose **… → Watch pinned**. Pulse includes every pin, even if your current search hides some. A single pin opens the detailed monitor. With two to eight pins you get a compact table. If you have more than eight, remove some pins before starting.

Each second the watchlist reads just those processes. The table shows CPU as a share of the whole computer, working set and private commit. Widen it to see a minute of CPU history on a 0–100% scale and the handle counts. A dash means the reading is unavailable or needs a second sample. The footer sums the live rows. Shared pages can count in several working sets, so their sum can exceed the physical RAM these processes use together.

To start without collecting the full process list, pass one to eight distinct positive process IDs separated by spaces. The first example watches your current PowerShell session. Replace the sample IDs in the second example with live PIDs.

```powershell
.\Pulse.exe --watch $PID
.\Pulse.exe --watch 1234 5678
```

Pulse records each process's creation time when you start watching. If a process exits, access fails or a PID changes hands, that row stops permanently and leaves the totals. Restart the monitor to choose a new instance. Minimizing or locking pauses sampling. **Esc** returns to the process table and restores the previous search and selection when available.

## Watching one process

Select a process and press **Ctrl+Enter**, or right-click it and choose **Inspect → Watch process**. Pulse switches to a compact view and pauses full process enumeration. You can use **… → Always on top** to keep the monitor visible. Press **Esc** or choose **← Processes** to restore the previous view, search and window placement. The list then refreshes from a new snapshot. Its system graphs and per-process peaks restart after the pause.

Watch reads CPU time, working set, private memory and handles once per second, including when another window is active. It ignores the list refresh interval. The CPU and working set graphs show up to one minute of samples. Each graph scales independently, starting at zero. CPU uses the same share of total processor capacity as the table and needs two samples. The time below the charts is cumulative process CPU time.

Minimizing or locking the session suspends sampling. Resuming starts a new graph so the missing interval cannot create a false spike. If the process exits or becomes inaccessible, Watch stops and keeps the last readings visible. A protected process may be visible in the full list while unavailable to Watch.

## Choosing a view

- **List** opens by default. It shows one row per live process.
- **Tree** shows children under their reported parent when both creation times are known and the parent is older. Missing, ambiguous and reused parents leave children at the top level. Sorting keeps siblings together. Indentation stops increasing after twelve levels.
- **Apps** groups repeated executable filenames, ignoring case. Two different installations with the same filename can share a group. A multi-executable application may have several groups. Expand a group to verify a member's path before acting. Single instances stay directly accessible.

**Not responding** appears in Apps when Windows flags a visible top-level window. A group inherits the warning if any member is affected. Expand it to see which process owns the window. Choose **Ctrl+K → Not responding** in any live view or combine `is:hung` with a name or PID. Pulse removes the warning on the next full scan after recovery. Press **F5** for an immediate check.

Windows takes several seconds to detect a stalled message loop. A long operation or a deliberate suspension can trigger the same warning. Background processes without a visible window and processes whose identity Pulse cannot verify are outside this check.

Group headers have no PID and cannot be closed or ended. CPU, working set, threads, read and write rates, handles, private commit and CPU time cover all members, even when a PID filter shows only part of the group. Missing readings give a dash for that total. Working sets can double-count shared pages. Group peak CPU is the largest observed individual member peak. It does not measure simultaneous group load.

Search shows matching processes with their ancestors or group headers. The count shows matching processes out of all processes. Search temporarily opens relevant branches. Clearing it restores your previous expansion choices. The views share one sampler.

## Appearance and icons

Pulse starts with the Windows app theme and follows Windows changes until you choose a theme yourself. Choose **Light theme** or **Dark theme** in **…** to override the system setting until you exit or select **Use system theme**. Windows high contrast takes priority and uses the native list and controls.

Icons load on a background thread as rows come into view. The cache holds up to 256 process identities and shares loaded icons across identical executable paths. Pulse skips UNC paths and drives that Windows does not report as fixed. Inaccessible programs and programs without an embedded icon use a generic window symbol. A group uses one member's icon. Check the selected member's path before acting.

## Reading the table

The initial sort is working set, largest first. Working set includes shared resident pages. Values are MiB. CPU is the share of total logical processor time, calculated from two samples. A dash means the measurement isn't available yet or couldn't be read. A single thread occupying one of eight logical processors reads approximately 12.5%. The header shows total CPU and the percentage of physical memory in use. The memory graph also shows free memory in GiB.

Both graphs run from 0 to 100% and share a time scale. It starts at five seconds and grows to show up to the last minute. Points are spaced by elapsed time, so refresh rate changes preserve their relative timing.

Shading highlights higher usage in the CPU, working set and peak CPU columns. Memory shading uses the share of installed physical memory. A square-root scale makes smaller differences easier to see. Use the numbers for precise comparisons.

**Peak CPU (60 s)** shows the largest sampled CPU percentage for each live process over the past minute. Sort descending to find a process that was busy a few seconds ago. The interval matters. Five-second readings average over longer periods and can smooth over a short spike. Peaks are held only in memory and disappear when the process exits or monitoring is suspended.

**Auto refresh** schedules the second reading about 150 ms after the first scan starts, allowing at least 50 ms after that scan finishes, then checks total CPU and available physical memory every second in the foreground. The footer shows the current interval between full process scans. Clicks, key presses and scrolling restore one-second scans for six seconds on fast systems. When the median of the last three scan times reaches 5 ms, ordinary input requests two seconds instead. Further input extends the fast period. F5 requests an immediate scan and keeps the full six seconds, even if you click again. While the window is inactive, Auto uses five-second scans.

Without input, Pulse can slow down after three seconds when CPU stays below 15% with no pressure or when collecting the process table is expensive. Otherwise the initial fast period lasts at least six seconds. Quiet periods use five-second scans, extending to seven seconds when the median scan takes at least 15 ms. When the load fluctuates, Pulse uses the median elapsed time of the last three successful Auto scans to decide how often to refresh the rows.

| Recent collection time | How Auto handles repeated activity without input |
| --- | --- |
| Under 5 ms | Allow a burst of two scans, then earn one scan every three seconds |
| 5 to under 10 ms | Allow one scan at a time, replenished every three seconds |
| 10 to under 15 ms | Allow one scan at a time, replenished every five seconds |
| 15 ms or longer | Allow one scan at a time, replenished every seven seconds |

A CPU rise of 12 percentage points, high CPU (60% or more) or a drop of 256 MiB in available memory requests faster scans. A CPU rise of 25 points, crossing into 85% CPU or losing at least 1 GiB of available memory triggers a full scan on that probe regardless of the interval. Missing counters restore one-second sampling. An isolated spike can settle after a follow-up when CPU drops back to within six points of the previous reading. High CPU can also settle after eight seconds within an eight-point range.

In foreground Auto mode the two overview graphs update every second, even when the process list refreshes every three, five or seven seconds. The header shows the latest system reading. Process rows still show averages between full scans. A graph update alone cannot refresh a process action or assign a spike to a particular process.

Choose **Every 1 s** to monitor short spikes or when pinning Pulse above another window. Auto can miss a short-lived process or average out an individual CPU spike that barely changes the system total. Choose **Every 5 s** for consistent lower overhead. The fixed modes bypass the extra checks. F5 requests a fresh sample in any mode. The refresh setting lasts until you exit.

### Inspecting a snapshot

| Refresh choice | Process rows | CPU and memory graphs |
| --- | --- | --- |
| Auto refresh | Every 1, 3, 5 or 7 seconds | Every second in the foreground |
| Every 1 s or Every 5 s | At the selected interval | At the selected interval |
| Pause list | Held until refresh | Every second |
| Manual · F5 | Held until refresh | Held until refresh |

Use **Pause list** when rows are moving too quickly to inspect and you still want to see overall load. Press **Pause** to toggle it, or use the refresh selector if your keyboard lacks that key. The footer shows the time of the last process snapshot. The graphs use system counters, so they cannot attribute new spikes to a process while the rows are held.

Both **Pause list** and **Manual · F5** hold the process table while you search, scroll, switch focus or move between List, Tree and Apps. Choose **Not responding** and press **F5** to check visible windows. Recent exits still ages and removes old entries.

After seven seconds Pulse pauses actions that need current process data. Press **F5** to refresh the selection and re-enable eligible actions. CPU and I/O rates need two samples less than eight seconds apart. After a longer gap, press **F5**, wait about a second and press **F5** again. Pulse cannot reliably infer exits across a long gap.

Other pages keep their own update schedules and can update the underlying snapshot. Returning to the table restores the selected refresh setting with the latest available snapshot. Explicit operations such as launching a new task can also request a reading. Choose **Auto refresh**, **Every 1 s** or **Every 5 s** to resume periodic sampling.

Minimizing the window, locking Windows, disconnecting the session or suspending the machine pauses process collection. Sampling resumes once the window is restored and the session is connected, awake and unlocked. Pulse also checks the session state at startup when Windows session notifications are available. In Pause list the graphs restart after resume. Press **F5** in either held mode to refresh the process data. The first sample after resume begins a new CPU interval. Processes that exit between samples can be missed. System idle PID 0 is excluded. The system CPU summary is unavailable above 64 logical processors in this version.

Native collection validates the Windows x64 record layout and checks Pulse's own PID and creation time. At the start of native collection, it also compares its own working set against two Windows readings. If this check or the query fails, Pulse switches to Tool Help and per-process queries, where some readings may be unavailable. It tries the native query again on the first scheduled scan after 30 seconds. If a returned batch fails layout or identity validation, Pulse discards it and stays in compatibility mode for the rest of the session.

## Monitoring from the Windows tray

Choose **… → Minimize to tray**, then minimize the window as usual. Pulse removes its taskbar button once Windows registers the meter. Look under the hidden icons arrow if the meter is missing from the taskbar corner. This option starts off every time Pulse launches. The Close button still exits.

The teal bar on the left shows total CPU usage. The blue bar on the right shows physical memory in use. Hover over the meter for percentages. A dash means the reading is unavailable. CPU needs a second reading, so the first value normally appears after about two seconds.

The meter updates every two seconds using only system counters. Full process scans and page monitoring stay paused. No process names or activity history appear in the tray. A session lock, disconnect or system suspend stops the meter too. Pulse takes a fresh CPU baseline when the session is available again.

Click the icon or use **Restore Pulse** in its right-click menu to return to the same window. In either held refresh mode, press **F5** for fresh process data. **Exit Pulse** closes the app. If the icon disappears, Pulse tries to register it again at the next reading. If registration fails, the minimized window stays accessible from the taskbar.

## Build and verify

Use stable Rust for x86_64-pc-windows-msvc, Visual Studio C++ Build Tools and the Windows SDK with rc.exe. The only direct crate dependency is windows-sys. Run from the repository root in PowerShell.

```powershell
cargo build --release --locked
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
.\tools\package.ps1
.\tools\launch-filter.ps1 -Runs 20 -Capture
.\tools\endurance.ps1 -Seconds 600
.\tools\smoke.ps1 -Seconds 30
.\tools\resize.ps1
.\tools\watch.ps1 -Seconds 30
.\tools\watch.ps1 -System -Seconds 40
.\tools\processors.ps1 -Seconds 20 -Capture
.\tools\grid-cost.ps1 -Baseline .\artifacts\v0.58.0\Pulse.exe -Seconds 20 -Frames 80
.\tools\spikes.ps1 -Seconds 20 -Capture
.\tools\columns.ps1 -Seconds 15 -Capture
.\tools\age.ps1 -Capture
.\tools\memory.ps1 -Capture
.\tools\growth.ps1 -Capture
.\tools\profile.ps1 -CompareMemory -Seconds 20
.\tools\profile.ps1 -CompareNewest -Seconds 20
.\tools\network.ps1 -Seconds 20 -Capture
.\tools\catalog.ps1 -Seconds 15 -Capture
.\tools\performance.ps1 -Seconds 20 -Capture
.\tools\throughput.ps1 -Seconds 20 -Capture
.\tools\grid-cost.ps1 -Throughput -Baseline .\artifacts\v0.61.0\Pulse.exe -Seconds 30 -Frames 80
.\tools\memory-view.ps1 -Seconds 15 -Capture
.\tools\activity.ps1 -Seconds 15 -Capture
.\tools\responsiveness.ps1 -Capture
.\tools\workspace.ps1 -Capture
.\tools\windows.ps1 -Capture -Seconds 20
.\tools\launch.ps1 -Capture
.\tools\tree.ps1 -Capture
.\tools\family.ps1 -Capture
.\tools\menus.ps1 -Capture
.\tools\sampling.ps1
.\tools\identity.ps1 -Capture
.\tools\filtered.ps1 -Seconds 25
.\tools\export.ps1
.\tools\navigation.ps1 -Capture
.\tools\users.ps1 -Capture
.\tools\app-history.ps1 -Capture
.\tools\files.ps1 -Capture
.\tools\exits.ps1
.\tools\profile.ps1 -Adaptive -Seconds 30
.\tools\profile.ps1 -CompareEco -Seconds 30
.\tools\manual.ps1 -Capture -Seconds 15
.\tools\manual.ps1 -LiveGraphs -Capture -Seconds 15
.\tools\filtered.ps1 -ComparePaused -Seconds 20
.\tools\tray.ps1 -Capture -Seconds 24
.\tools\leaders.ps1 -Capture
.\tools\profile.ps1 -Interact -Baseline .\artifacts\v0.55.0\Pulse.exe -Seconds 21
```

Run `.\tools\watchlist.ps1 -Seconds 600 -Capture` to measure the compact table with eight disposable children. It checks a memory increase, a burst of CPU work, the live total, a return to idle, a process exit, the minimum window size, monitoring two pins across a filter, restoring selection, launching one watch directly and handling exits while minimized. The optional screenshots show the fixture names and PIDs.

### Comparing builds and recovery workflows

Run `powershell.exe -NoProfile -File .\tools\compare-watches.ps1 -Baseline .\artifacts\v0.69.0\Pulse.exe` in the source workspace. Both builds watch the same eight idle children. The script waits 65 seconds for the charts to fill, measures two minutes of CPU time and memory, then verifies that both builds detect a child exit. Keep both windows open and unminimized. Add `-Exe` to select a different current build or `-Seconds` to change the measurement interval.

The validation kit includes a practice environment for the original recovery study. Run `powershell.exe -NoProfile -File .\tools\recovery.ps1 -SelfTest` to exercise all three setups without recording a human trial. A new pair of identically named disposable apps opens for each task. The first pair has distinct window titles, one member of the second pair uses a busy CPU thread, and the final pair contains one stalled window. Closing the controller releases the fixtures. It does not install or control other task managers.

For moderated testing, see the [comparison instructions](tools/Checks.txt). Participant and round numbers assign one of four task managers in a balanced order. Each local trial records the outcome, elapsed time including reading and entering an answer, and confidence. The script counts blank responses as skips and responses after 60 seconds as timeouts. Automated setup checks provide no evidence about human performance.

Use `powershell.exe -NoProfile -File .\tools\recovery-report.ps1` to summarize a single study. The report lists each tool and task, separates missing trials from explicit skips and reports wrong selections alongside completion times and confidence. It rejects duplicate participant, round and task combinations. Use `-Root` to select another folder of trial directories or `-SelfTest` to verify the calculations in memory.

### Run the milestone checks

Run `powershell.exe -NoProfile -File .\tools\acceptance.ps1` from the project directory after fetching the locked dependencies. It runs the model tests, builds standard and diagnostic binaries, drives disposable Windows fixtures, then measures resource use for ten minutes. Keep the desktop available and leave the test windows open. The runner writes a timestamped log under `artifacts\acceptance`. It records benchmark values separately from functional pass or fail results.

| Option | Scope |
|---|---|
| `-Suite Model` | Formatting, Clippy, release tests, simulated scaling and contrast layouts, accelerated churn and ten comparisons of native and Win32 counters |
| `-Suite Timing` | Warm launch, busy-process launch, stalled collector and live and held interactions with observed desktop CPU load |
| `-Suite Loaded` | The same tests with low-priority workers targeting 80% total CPU on a test desktop. The workers stop when the tests finish or after four minutes. |
| `-Suite Desktop` | 50 warm launches, 50 busy-process launches, 100 trials per interaction with held and live rows, layout, navigation and recovery |
| `-Suite Endurance` | Auto, fixed one-second refresh, minimized and simulated session lock in separate processes |
| `-Suite Churn` | Two hours of live, one-second sampling and repeated child starts, selection, exit and stale-action checks. Use `-Quick` for 30 seconds. |
| `-Baseline .\artifacts\v0.66.0\Pulse.exe` | Include an earlier version running Auto alongside the endurance fixtures |
| `-Quick` | Reduce launch trials to five, interaction trials to ten and endurance to 30 seconds for a smoke check |

For a PC without Rust, extract the [updated validation kit](dist/Pulse-0.78.0-checks-win-x64.zip) to a writable folder and run `powershell.exe -NoProfile -File .\tools\acceptance.ps1 -Prebuilt` from that folder. It uses the packaged binaries and skips the source-level tests. The kit includes a separate diagnostic build that can delay the first or second scan. It also includes test fixture code and [instructions](tools/Checks.txt). Build it with `powershell.exe -NoProfile -File .\tools\package-checks.ps1`. To preserve the existing portable release and create a dated kit, add `-Supplement 20261230`.

Timing and Loaded use aggregate Windows counters on systems with up to 64 logical processors in one group. Check the observed mean and fraction of half-second intervals within 75–85% before interpreting a loaded run. Loaded is opt-in. The default suite uses a synthetic clock for two hours of process churn. The separate `-Suite Churn` run uses real time. The simulated lock sends a Windows session notification to one fixture and leaves the desktop unlocked. Keep the log local if it contains machine paths or process IDs.

By default, `-Suite Churn` stops on lock, disconnection, unknown session state or an observation gap over five seconds. Add `-WaitForUnlock` to wait before launch and pause the test clock across these interruptions. The cumulative wait limit is 7,200 seconds, adjustable with `-MaxPauseSeconds`. The timer excludes the entire interval between the last confirmed unlocked observation and the next one after an interruption. The test requires at least 240 cycles in two active hours and a fresh child after the last interruption. Report resumed runs separately. CPU rates use wall time, including any breaks during the run.

On a machine without an uninterrupted interactive desktop, `cargo test --release --locked live_worker_churn -- --ignored --nocapture` runs the one-second process worker, filters, exit history and identity lookup for two hours. It starts a disposable process every 30 seconds, closes its input pipe and checks that its identity disappears and stays gone. Set `PULSE_CHURN_QUICK=1` for six cycles in 30 seconds. This test exercises the worker and model. The interactive suite separately checks selection and action controls in a real window.

The portable output is `target\release\pulse.exe`. The tests include a live snapshot cross-check and a force-end check against a disposable child of the test binary. The ignored sleeper is the child fixture. The optional collector microbenchmark runs with `cargo test --release --locked profile_collection -- --ignored --nocapture`.

The smoke script needs an interactive Windows desktop and Windows PowerShell. It launches a test instance and a temporary family of three PulseFixture processes to check tree and group navigation. It checks theme switching and restoration when high contrast is off. It measures one-second and five-second refresh in List and samples both other views at one second, then checks minimize and restore. With `-CheckPaint`, keep the window unobstructed. A fixture touches 16 MiB of memory and the test checks that the working set column changes while the PID column stays stable. The fixture then starts standby threads in its children, moving them ahead of their selected parent in a thread-count sort. The test compares the live rows with a full repaint after each move and after keyboard selection changes.

The optional `-Capture` switch writes PNG files in `artifacts` for the unfiltered overview, process details, both themes when available, Tree, Apps, a search with no results and a `host.exe` search after the history has filled. These can include local paths, process IDs, matching process names and names of parent processes.

Run `./tools/startup.ps1 -Runs 50 -ShowSamples` to time warm launches through the first nonempty list query. Add `-Baseline` with the path to another Pulse build to alternate the launch order. Each build gets one unmeasured warm-up. These launches open and close real windows on your desktop.

Add `-Search` to measure both launch through first search and the time from the first populated list through first search. After a nonempty list responds, the test posts the character `p` to Pulse's own search field. It checks the text, waits for a smaller nonempty result set and checks that the edit and list have no pending paint regions. It then queries the count again to check that the UI thread is responding. The probe calculates the difference within each launch before computing percentiles. The timing includes polling overhead and excludes final desktop composition and monitor latency.

Add `-Inspect` to include search and two more checkpoints. After the search probe, the script filters to the launched Pulse instance by PID, selects it with the Down arrow and opens Details with Enter. It measures each action separately, including pending paints, and verifies that the path matches the executable. The Details measurement includes the first path lookup.

Run `./tools/startup-layout.ps1` to check the first window against the same window resized away and back. The test compares the bounds of 22 native controls and six column widths, checks that the table contains processes and verifies the active sidebar page. Add `-Capture` to save a post-check screenshot filtered to the test process.

For a breakdown of launch time, build a separate diagnostic executable and run it in the standard light or dark theme.

```powershell
cargo build --release --locked --features startup-trace --target-dir target/trace
.\tools\startup-trace.ps1 -Runs 5
.\tools\startup-trace.ps1 -Runs 24 -Summary
.\tools\startup-trace.ps1 -Search -Display 1 -Runs 50 -Summary -ShowSamples
.\tools\launch-filter.ps1 -Trace .\target\trace\release\pulse.exe -Runs 20 -Capture
```

The diagnostic build accepts `PULSE_TEST_STALL=1` for a one-time two-second delay in the process collector. The launch-filter fixture sets it only for its diagnostic children. It types a different search, verifies the first result and checks that an empty result repaints and that closing the app stays responsive. The regular executable contains no delay switch or trace collector.

The endurance fixture runs Auto with foreground policy, fixed one-second refresh, minimized and simulated session lock in four separate windows. It sends a session notification to one Pulse window without locking the computer. It checks memory, handles, CPU time and whether held snapshots pick up a newly launched process only after restore or simulated unlock.

The package script builds from the local Cargo cache, checks the executable version and verifies every file in the ZIP. Run the initial Cargo build before packaging to populate the cache.

Raw output is in microseconds. The launcher measures `spawn` from the start request until Windows returns a process object, and `entry` from that same request until Pulse enters Rust `main`. These intervals overlap. With `-Search`, the launcher also timestamps `window_seen`, `rows_seen`, `input`, `filtered` and `desktop` from the start request. Pulse’s own events are relative to `main`. The collector records `scan` and `scanned`. The UI records `rows` when it applies the snapshot, `show` when Windows returns from showing the window and `paint` at the first nonempty list's custom post-paint callback. By default, recording stops at that callback, so some launches finish tracing before the other events. The diagnostic build writes only stage names and times to the temporary file supplied by the script. With `-Summary`, the script reports median and 95th percentile durations in milliseconds. Use `-Baseline` with a second diagnostic build containing the same checkpoints to alternate the launch order. The first process scan runs concurrently with window creation and is included in elapsed time. The first populated paint measures the app’s drawing work up to the callback. Windows may present the frame later. The standard build omits the tracing code.

Run `./tools/profile.ps1 -Seconds 30` to measure the default List view with refresh fixed at one second. The script reads kernel and user CPU time together and reports their sum as total CPU time. The fixed-rate profile reports the UI thread's cycles and CPU time separately. It estimates the combined cost of all other threads by subtracting UI time from the process totals. These counters cannot identify individual Windows calls. Add `-Baseline` with another Pulse executable to run both together, twice, swapping launch order. The windows are staggered by 400 ms and warm up for at least three seconds. Keep both windows open and avoid interacting with them during the measurement. CPU cycles vary with processor frequency, so compare them on the same machine and report CPU time separately.

With `-Adaptive` alone, the profiler compares Auto against fixed one-second refresh and checks whether a keystroke wakes Auto. With both `-Adaptive` and `-Baseline`, it runs the foreground Auto policy on both builds and swaps launch order for the second round. With `-Interact -Baseline`, the profiler also sends Home to each empty search box at the start and every seven seconds. Windows can still change activation during the comparison.

Run `./tools/filtered.ps1` to compare a company search with an unfiltered table. Both windows have Details open on the same executable. Add `-Baseline` with another build to run the same company search on both versions. The script requests foreground Auto, reverses launch order for the second round and checks the selected file path at both ends of each measurement. Add `-Fixed` for one-second process refresh. Use `-ComparePaused` on its own to compare Pause list with Auto while both windows show the same company search and Details. The two windows can have different process counts when Windows starts or stops processes during a run.

See the [research report](research.html) for the design rationale, a separate enumeration benchmark and proposed performance targets. UI test timings measure when a control responds and exclude presentation latency. They do not certify the proposed targets under load.

## Table repainting in 0.78

[Portable Windows app](dist/Pulse-0.78.0-win-x64.zip) | [Validation kit](dist/Pulse-0.78.0-checks-win-x64.zip) | [Verification](artifacts/v0.78.0/verification.txt) | [Source](artifacts/v0.78.0/source.zip)

The [row renderer](src/ui/paint.rs) now restores the font, text color, background color and background mode directly after drawing a row. The name column still saves the full Windows drawing context because it clips icons and tree markers. Pulse keeps the same sampling rate, sorting rules and selection behavior.

The [repaint comparison](tools/paint.ps1) opens both builds, waits for CPU readings, then holds both tables on Manual. It checks display scale and table geometry before replaying matching regions. Each round alternates which build draws first for each frame. The next round reverses launch order. This limits the effect of changes in desktop activity. The two snapshots can contain different process data.

```powershell
powershell.exe -NoProfile -File .\tools\paint.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.77.0\Pulse.exe -Frames 64 -Rounds 6
```

The [packaged builds](artifacts/v0.78.0/paint.txt) each drew 64 measured frames per pattern in each of six rounds. The two middle columns show the median of the six round medians in millions of UI thread cycles. The [paired reduction](artifacts/v0.78.0/paint-summary.txt) is the median percentage saved within a round. These timings end when the control finishes painting and exclude desktop presentation.

| Region | 0.77 | 0.78 | Paired reduction | Rounds using fewer cycles |
| --- | ---: | ---: | ---: | ---: |
| Scattered cells | 3.525 | 3.099 | 9.77% | 5 of 6 |
| Four numeric columns | 3.983 | 3.545 | 7.99% | 6 of 6 |
| Table body | 8.881 | 8.492 | 3.02% | 4 of 6 |

An earlier [text width cache](artifacts/v0.78.0/width-cache.txt) reduced numeric repaint cycles in only two of six rounds. It was removed. The [drawing state experiment](artifacts/v0.78.0/row-state.txt) improved numeric repaint costs in all six rounds. The packaged comparison above includes a longer warm-up before switching to Manual.

The [model suite](artifacts/v0.78.0/model.txt) passed 232 standard tests, the three two-hour simulations and 360 layouts. All 4,214 CPU and transfer comparisons were within bounds. One working-set outlier matched on recheck. The new [drawing state regression](artifacts/v0.78.0/row-test.txt) checks a full row, a numeric clip and an unavailable row on the same drawing surface.

The [packaged desktop suite](artifacts/v0.78.0/desktop.txt) passed all 22 quick checks in one run, including 1,120 live resize comparisons, row reordering and deselection, launch filtering, MSAA names and selection, tray behavior and simulated suspend and resume. The [single-build repaint test](artifacts/v0.78.0/single.txt) also completed. A [clean rebuild](artifacts/v0.78.0/clean-code.txt) produced the same executable code section. The [diagnostic build](artifacts/v0.78.0/clean-tests.txt) passed 232 standard tests. The [portable ZIP](artifacts/v0.78.0/package.txt) is 510,808 bytes and unpacks to 1,021,739 bytes. The kit contains 52 files.

### Fixed-rate profile on 0.78

Two [45-second comparisons](artifacts/v0.78.0/profile.txt) ran the unfiltered table at one refresh per second. The builds ran together with launch order reversed for the second round. The table shows CPU milliseconds per second. The UI column combines the window thread's kernel and user time. The remaining thread time includes collection, icon work and any other background activity.

| Round | Version | Rows at end | UI | Other threads | Whole process | Private MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.77 | 612 | 6.921 | 8.305 | 15.23 | 4.10 |
| 1 | 0.78 | 611 | 5.194 | 9.349 | 14.54 | 4.06 |
| 2 | 0.77 | 592 | 7.273 | 6.581 | 13.85 | 3.87 |
| 2 | 0.78 | 592 | 5.890 | 8.315 | 14.20 | 3.89 |

The UI thread used less CPU time in both rounds. The difference in whole-process CPU changed direction. Both builds exceeded the 5 ms/s budget. These short profiles allow overlapping windows. Use the separate ten-minute visibility test to evaluate the full target.

### Ten-minute visibility trial on 0.78

The [complete trial on display 2](artifacts/v0.78.0/visible-second.txt) passed all 600 one-second exposure checks in ordinary window mode. The unfiltered table refreshed once per second with 420 to 526 rows at the checkpoints. Mean desktop CPU was 32.83%.

| Measurement | Observed | Target |
| --- | ---: | ---: |
| Whole-process CPU | 10.57 ms/s | At most 5 ms/s |
| Highest private memory at a checkpoint | 3.80 MiB | At most 25 MiB |

The UI thread accounted for 3.411 CPU ms/s and the other threads together accounted for 7.161 ms/s, including 6.901 in kernel mode. The background work alone exceeded the whole-app budget. The counters do not identify which Windows calls accounted for that time. The [12 cumulative readings](artifacts/v0.78.0/cost-check.txt) agree with the process totals within rounding precision. The final working set was 14.96 MiB. Handle count went from 155 to 153. GDI and USER counts stayed at 66 and 54 at both endpoints.

On display 1, the [first attempt](artifacts/v0.78.0/visible.txt) recorded 4.95 CPU ms/s at the four-minute checkpoint before another window covered the table at second 297. The [Always on top attempt](artifacts/v0.78.0/visible-top.txt) failed the initial pixel check. Neither attempt counts toward the ten-minute target.

## Starting the sampler in 0.77

[Portable Windows app](dist/Pulse-0.77.0-win-x64.zip) | [Validation kit](dist/Pulse-0.77.0-checks-win-x64.zip) | [Verification](artifacts/v0.77.0/verification.txt) | [Source](artifacts/v0.77.0/source.zip)

Pulse now [queues the sampler](src/workers.rs) on the Windows thread pool while the main thread builds the controls. Previously the main thread waited for Windows to create a dedicated sampler thread. If [submission](https://learn.microsoft.com/en-us/windows/win32/api/threadpoolapiset/nf-threadpoolapiset-trysubmitthreadpoolcallback) fails, Pulse still uses the dedicated thread. The callback tells Windows that [it can run for the session](https://learn.microsoft.com/en-us/windows/win32/api/threadpoolapiset/nf-threadpoolapiset-callbackmayrunlong). Sampling intervals, process identity checks and the work required for a useful CPU reading are unchanged.

The [launch trace](tools/startup-trace.ps1) now reports submission time on the UI thread and elapsed time from submission to the first sampler instruction. These intervals overlap. A 0.76 baseline reports thread creation time instead. The [first experiment](artifacts/v0.77.0/initial.txt) queued a callback just to start another thread. This produced a window quickly but delayed the first rows. In the [second experiment](artifacts/v0.77.0/pool.txt), the callback ran the collector itself. Across 25 alternating diagnostic launches per build, median time from entering Rust to drawing the first populated list fell from 110.47 to 78.33 ms.

### Paired results on 0.77

The [packaged diagnostic builds](artifacts/v0.77.0/trace-pair.txt) ran 50 times each, alternating launch order. From entering Rust to drawing a populated list, median time fell from 125.91 to 98.03 ms and p95 from 257.33 to 154.24 ms. Version 0.77 was faster in 37 pairs for that interval. Submitting the sampler took 0.21 ms at the median. Thread creation on the 0.76 UI thread took 22.75 ms at the median.

The following runs used **portable release executables** on display 1. They include process creation, posting a character, filtered rows, placement and desktop pixel comparison. Each row represents 50 pairs. The ordinary run was busy, so the 250 ms idle target remains untested.

| Desktop load | 0.76 median / p95 | 0.77 median / p95 | Faster on 0.77 | Over 500 ms on 0.76 / 0.77 |
| --- | ---: | ---: | ---: | ---: |
| [Observed, 70.8% CPU](artifacts/v0.77.0/paired.txt) | 738.93 / 2,288.50 ms | 580.64 / 2,193.49 ms | 26 of 50 | 33 / 33 |
| [Loaded, 80.1% CPU](artifacts/v0.77.0/paired-loaded.txt) | 783.63 / 1,948.11 ms | 672.43 / 1,499.19 ms | 34 of 50 | 42 / 36 |

The loaded run missed 500 ms. CPU was in the 75–85% band for 91 of 187 half-second observations. The two slowest stages varied by launch. In the slowest 0.77 launch Windows took 1,056.72 ms to return the process handle. In the next slowest, another 969.03 ms elapsed between that return and the first window observation. Compare results within a run because background activity changed substantially between trials.

The [model suite](artifacts/v0.77.0/model.txt) passed 231 standard tests, 360 control layouts and all three replay sizes. The new regression exercises both the real pool and a rejected submission. CPU time and transfer totals stayed within bounds for 4,576 comparisons each. All seven initial working-set discrepancies matched on immediate recheck. The [final package checks](artifacts/v0.77.0/final-kit.txt) verified all 50 kit entries. The app ZIP is 510,844 bytes and the unpacked portable payload is 1,021,227 bytes.

A [fresh build](artifacts/v0.77.0/clean-code.txt) produced the same executable code section. The [diagnostic test build](artifacts/v0.77.0/clean-tests.txt) passed 231 tests. The [sampler regression](artifacts/v0.77.0/sampler-test.txt) verified that each path ran once off the calling thread and released its sender.

Windows locked after the paired runs. The [additional frame test](artifacts/v0.77.0/frames-loaded.txt) and [loaded search trace](artifacts/v0.77.0/trace-loaded.txt) stopped before measurement. The [initial desktop suite](artifacts/v0.77.0/desktop.txt) ran while locked. Six of 22 commands returned success, including 1,120 resize comparisons. The other 16 failed. The run cannot establish interactive correctness. The [final validation kit](artifacts/v0.77.0/final-kit.txt) checks the session before and after each desktop fixture. Both [Windows PowerShell](artifacts/v0.77.0/gate-powershell.exe.txt) and [PowerShell 7](artifacts/v0.77.0/gate-pwsh.exe.txt) stopped before the first fixture and logged `INCOMPLETE` while locked. The churn test keeps its separate pause and resume policy.

The [physical lock trial](artifacts/v0.77.0/locked.txt) launched Pulse while Windows was locked. The last intact checkpoint at 546.6 seconds shows 3.86 MiB private memory and 159 handles. The original summary recorded 0.1548 CPU ms/s over 605.43 seconds, but the end of the raw log was lost. Repeat the ten-minute test and verify resume on physical unlock before counting this result.

### Desktop checks after restart on 0.77

The [single observation](artifacts/v0.77.0/first-after.txt) reached a visible search in 181.62 ms about 43 minutes after boot. Prior launches and cache state were unknown. The [loaded diagnostic run](artifacts/v0.77.0/trace-repeat.txt) recorded p95 of 130.71 ms to populated paint and 204.85 ms to visible search across 50 launches at 81.2% mean CPU.

In the [first loaded portable run](artifacts/v0.77.0/frames-repeat.txt) at 79.8% mean CPU, p95 was 221.13 ms to visible search and 333.80 ms to the first positive CPU reading. All 50 searches finished within 250 ms. The interaction test then stopped because the list was covered or off screen. Windows returned the process handle in 3.57 ms at p95, far sooner than in several pre-restart launches. The same executable produced both sets of results, so the faster timings after restart cannot be attributed to the sampler change alone.

Both repeats completed on the [same Windows 11 desktop](artifacts/v0.77.0/host-after.json). Each cell gives median / p95 / maximum in milliseconds through desktop pixel confirmation. There were 50 launches per startup measure and 100 samples per interaction.

| Measure | [Ordinary, 28.3% CPU](artifacts/v0.77.0/frames-ordinary.txt) | [Loaded, 79.9% CPU](artifacts/v0.77.0/frames-retry.txt) |
| --- | ---: | ---: |
| Visible typed search | 102.83 / 122.84 / 140.61 | 127.21 / 178.31 / 187.52 |
| First positive CPU reading | 220.69 / 225.62 / 233.59 | 220.18 / 228.14 / 241.91 |
| Filter | 33.39 / 36.06 / 66.49 | 33.02 / 35.35 / 65.78 |
| Select | 16.75 / 18.56 / 30.19 | 16.89 / 18.03 / 33.56 |
| Reverse PID order | 16.71 / 18.63 / 51.51 | 16.54 / 17.37 / 19.09 |

The loaded repeat met the timing targets. CPU was in the requested 75–85% range for 36 of 58 intervals. The ordinary desktop was busy enough to leave the idle trial open. In separate CPU sorts with live updates, the same busy process stayed selected through all 200 changes. The [ordinary run](artifacts/v0.77.0/sort.txt) at 15.9% CPU measured 16.86 / 18.52 / 19.65 ms. The [loaded run](artifacts/v0.77.0/sort-loaded.txt) at 79.4% CPU measured 16.78 / 21.23 / 34.90 ms.

The [unlocked quick suite](artifacts/v0.77.0/desktop-repeat.txt) passed 20 of 22 commands, including 1,120 live resize comparisons. The paused search timed out and a live thread-count filter failed to remove a changed row. The [interaction](artifacts/v0.77.0/interactions-retry.txt) and [smoke](artifacts/v0.77.0/smoke-retry.txt) reruns both passed unchanged. The cause of the two failures is unresolved. The [30-second endurance check](artifacts/v0.77.0/endurance-repeat.txt) confirmed that minimized and simulated-lock windows excluded a new process until restore or unlock, then showed it.

### CPU time by thread on 0.77

The [updated kit](dist/Pulse-0.77.0-checks-20261230-win-x64.zip) includes the [profiler](tools/profile.ps1) and records CPU time for the UI thread and the rest of Pulse. The [verification record](artifacts/v0.77.0/20261230/verification.txt) covers the kit, its [source](artifacts/v0.77.0/20261230/source.zip) and the unchanged application.

A [120-second profile](artifacts/v0.77.0/20261230/profile.txt) of the unfiltered table at one refresh per second ended with 390 rows and 3.70 MiB of private memory. Pulse used **14.42 CPU ms/s**. Both the UI thread and the other threads together exceeded the 5 ms/s budget for the whole application. This diagnostic run allowed other windows to cover the table.

| CPU ms/s | Kernel | User | Total |
| --- | ---: | ---: | ---: |
| UI thread | 5.196 | 1.169 | 6.365 |
| All other threads | 7.794 | 0.260 | 8.054 |

The UI reading falls inside the process measurement interval. The remainder includes every other thread, including those that exited during measurement. Windows accounts for CPU time in coarse increments. The components agree with the reported total within rounding.

The ten-minute visibility trial remains open. On the first display, the topmost fixture was [covered at second 51](artifacts/v0.77.0/visible.txt), then [hidden or moved at second 19](artifacts/v0.77.0/visible-repeat.txt) on a repeat. The updated kit now takes cumulative readings at seconds 10 and 30, then every minute and at completion. The [schedule check](artifacts/v0.77.0/20261230/schedule.txt) covered every supported duration. With Always on top off, the [first display](artifacts/v0.77.0/20261230/visible.txt) failed the initial pixel comparison and a [short check on the second display](artifacts/v0.77.0/20261230/visible-short.txt) lost the test window at second one. Neither attempt reached the first checkpoint.

## Fixed-rate CPU cost on 0.76

The [ten-minute trial](artifacts/v0.76.0/20261230/resource-top-1449.txt) passed all 600 one-second visibility checks with Always on top enabled on the disposable window. The release executable refreshed the full table once a second. Minute checkpoints ranged from 514 to 558 rows and desktop CPU averaged 43.42%. Pulse averaged **12.71 CPU ms/s**, above the 5 ms/s target. Kernel time accounted for 12.34 ms/s. Private memory stayed within 25 MiB at every checkpoint, reaching 4.53 MiB at the end. Working set ended at 17.67 MiB and the handle count went from 170 to 168.

To repeat on a dedicated test monitor, choose its one-based display number. The test stops if the sampled area is covered.

```powershell
powershell.exe -NoProfile -File .\tools\visible-cost.ps1 -Exe .\dist\Pulse.exe -Seconds 600 -Display 1 -KeepVisible
```

The [ordinary visible trial](artifacts/v0.76.0/20261230/resource-1438.txt) ran on display 1 with the unfiltered table refreshing once per second. Another window covered the sampled rows at second 293. The first minutes overlapped with recycling old test fixtures. At second 240 the desktop averaged 61.11% CPU and Pulse used 4.70 MiB private. Pulse had already consumed 5.64 CPU seconds, exceeding the 3 seconds allowed over ten minutes. The average to that checkpoint was 23.50 ms/s, including 20.77 in kernel mode. The test stopped before it could establish a ten-minute average.

The [collector benchmarks](src/collect/benchmark.rs) now separate kernel and user CPU time. Each fixed-rate test ran in its own process for 120 seconds after warm-up. The CPU figures cover the collecting thread and its checks. Process identity requires a creation time. A CPU rate requires consecutive samples of the same process.

| Method | Verified / observed | With CPU and working set | Desktop CPU | Thread CPU ms/s | Kernel / user ms/s | Scan p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Native](artifacts/v0.76.0/20261230/fixed_rate_native-cpu.txt) | 67,588 / 67,588 | 65,732 | 55.93% | 2.213 | 2.213 / 0.000 | 17.885 |
| [Win32](artifacts/v0.76.0/20261230/fixed_rate_win32-cpu.txt) | 51,075 / 70,553 | 49,264 | 50.13% | 20.700 | 19.919 / 0.781 | 51.758 |

In a separate [rotating comparison](artifacts/v0.76.0/20261230/compare_collectors-cpu.txt), 120 native queries without parsing averaged 10.286 CPU ms per call. Parsing a saved buffer averaged 0.130 CPU ms. Windows accounts for thread time in coarse increments. A zero reading means no time was recorded in that mode. The desktop workload, sampling cadence and work included differ across these tests. Only the visible test measures the whole application.

Run the [fixed-rate commands](#collector-coverage-at-one-second) independently. Use `cargo test --release --offline --locked collect::benchmark::compare_collectors -- --exact --ignored --nocapture` for the rotating comparison.

## Diagnosing slow launches on 0.76

[30 December validation kit](dist/Pulse-0.76.0-checks-20261230-win-x64.zip) | [Verification](artifacts/v0.76.0/20261230/verification.txt) | [Source](artifacts/v0.76.0/20261230/source.zip)

The portable application is unchanged. The [desktop test](tools/frame-timing.ps1) now reports how long each of the three slowest launches spent in successive stages. A slow return from process creation can overlap work inside Pulse. These timings show when the test saw each milestone. They cannot identify which Windows component caused a delay.

The following p95 measurements used the portable 0.76.0 executable on display 1. Each run covered 50 warm launches, 50 busy process checks and 100 trials per interaction. The times include placing the window and matching desktop pixels.

| Workload | Typed search | Busy PID | Filter | Select | Reverse PID sort |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Observed, 61.3% CPU](artifacts/v0.76.0/20261230/frames.txt) | 324.85 ms | 1,176.81 ms | 61.27 ms | 18.26 ms | 19.34 ms |
| [Loaded, 80.0% CPU](artifacts/v0.76.0/20261230/frames-loaded.txt) | 1,214.31 ms | 552.39 ms | 36.34 ms | 18.94 ms | 19.36 ms |

Seven loaded searches exceeded 500 ms. Four of them crossed that threshold before process creation returned, and six crossed it before desktop capture. For the three slowest, process creation alone took 2,055, 824 and 597 ms to return. From the first observed rows to confirmation of filtered paint took 19, 17 and 13 ms respectively. The loaded run met the busy PID and interaction budgets. The ordinary run was too busy to establish idle performance.

The kit also includes a [diagnostic search trace](tools/startup-trace.ps1). Use `-Search -Summary -ShowSamples` with the matching diagnostic executable. Add `-Loaded` for controlled CPU load. The launcher posts one character to the test window and waits for matching desktop pixels before requesting the trace file. Each sample links the launch to the filter handler, list paint and desktop check using the same Windows performance counter. The slowest three rows show consecutive intervals from the same launch. The other summary rows overlap and their percentiles can come from different launches.

In 50 [ordinary diagnostic trials](artifacts/v0.76.0/20261230/search.txt) at 39.8% CPU, visible search reached p95 of 215.66 ms. In 50 [loaded diagnostic trials](artifacts/v0.76.0/20261230/search-loaded.txt) at 79.8% CPU, it reached 266.29 ms. The slowest loaded trial took 428.16 ms, including 148.84 ms to enter Rust, 181.19 ms in sampler thread creation and 3.67 ms applying the filter. These runs happened separately from the release trials. The difference cannot establish a speedup or explain every slow launch.

The [model suite](artifacts/v0.76.0/20261230/model.txt) and [diagnostic tests](artifacts/v0.76.0/20261230/tests-trace.txt) each passed 230 standard tests. The model suite also passed 360 layouts and the three replay sizes. CPU time and transfer totals stayed within bounds for 3,368 comparisons each. All four initial working-set discrepancies matched on immediate recheck. The [stalled collector checks](artifacts/v0.76.0/20261230/launch-filter.txt) passed. The [ordinary](artifacts/v0.76.0/20261230/visible-primary.txt) and [topmost](artifacts/v0.76.0/20261230/visible-topmost.txt) resource trials stopped at the visibility check before measurement.

## High contrast selections in 0.76

[Portable Windows app](dist/Pulse-0.76.0-win-x64.zip) | [Test kit](dist/Pulse-0.76.0-checks-win-x64.zip) | [Original plan](DEVELOPMENT.md#original-plan-status) | [Verification](artifacts/v0.76.0/verification.txt) | [Source](artifacts/v0.76.0/source.zip)

Windows contrast themes can assign the same color to ordinary text and a selection background. Pulse now pairs highlighted surfaces with the Windows highlight text color on Users, file details, processor charts, network connections and scheduling controls. Pressed dialog buttons use the same pair. In the affinity grid, a dotted outline identifies the keyboard cursor separately from the processors selected for use.

A [regression test](src/ui/paint/tests.rs) draws a session row and switches between file information tabs on an off-screen Windows bitmap. It uses white selections on black and black selections on white, with ordinary text deliberately matching the selection background. The [previous renderer](artifacts/v0.76.0/before.txt) produced an empty-looking highlight. The [corrected renderer](artifacts/v0.76.0/after.txt) passed both palettes. These tests leave Windows settings untouched. Real contrast themes and Narrator still need a separate check.

The [model suite](artifacts/v0.76.0/model.txt) passed 230 standard tests, 360 control layouts and the three simulated two-hour workloads. All 3,951 comparisons per counter stayed within bounds. A [clean rebuild](artifacts/v0.76.0/verification.txt) reproduced the release code section.

For a dedicated monitor, the [visible cost check](tools/visible-cost.ps1) now accepts `-KeepVisible` with an explicit display number. It enables **Always on top** only on its disposable Pulse window and records that choice. Moving to another monitor, minimizing, turning off the option or covering a sampled point stops the measurement. Other field timings keep ordinary window placement.

```powershell
powershell.exe -NoProfile -File .\tools\visible-cost.ps1 -Exe .\Pulse.exe -Display 2 -KeepVisible
```

### Desktop checks on 0.76

The [packaged suite](artifacts/v0.76.0/desktop.txt) passed 20 of 22 commands on the first attempt, including 1,120 resize comparisons. The [smoke test](artifacts/v0.76.0/smoke-repeat.txt) timed out waiting for the fixture family and the [window test](artifacts/v0.76.0/windows-repeat.txt) missed a popup. Both passed separately. The [network check](artifacts/v0.76.0/network-repeat.txt) passed on retry after a menu timeout. [Users](artifacts/v0.76.0/users.txt), [processor charts](artifacts/v0.76.0/processors.txt) and [file security](artifacts/v0.76.0/security.txt) passed. The [native accessibility check](artifacts/v0.76.0/uia-repeat.txt) verified the selected name and PID with MSAA and UI Automation.

The [field test](artifacts/v0.76.0/field/commands.csv) completed five of six commands on [Windows 11 build 26100.4351](artifacts/v0.76.0/field/environment.json). The workstation had 635 processes at the start. In the [ordinary run](artifacts/v0.76.0/field/frames.txt), desktop CPU averaged 68.0%, outside the planned idle and controlled-load conditions. Across 50 launches, typed search reached a median of 260.33 ms, p95 of 804.68 ms and maximum of 1,373.02 ms. Returning from process creation alone reached p95 of 464.67 ms. The first useful CPU reading reached p95 of 741.27 ms. Filtering, selecting and reversing PID order reached p95 of 49.82, 18.24 and 33.24 ms across 100 trials each.

The [live CPU sort](artifacts/v0.76.0/field/cpu-sort.txt) retained all 100 selections, with p95 of 33.78 ms at 63.1% mean system CPU. All [ten moves and restores](artifacts/v0.76.0/field/displays.txt) passed at 96 DPI. The [five-second rehearsal](artifacts/v0.76.0/visible-cost.txt) passed. In the [longer trial](artifacts/v0.76.0/field/visible.txt), another window covered the list at second 112 even with Always on top enabled. At the one-minute checkpoint Pulse averaged 16.40 CPU ms/s, including 15.10 in the kernel, with 4.39 MiB private. The [later ten-minute measurement](#fixed-rate-cpu-cost-on-076) completed on display 1.

In the separate [loaded run](artifacts/v0.76.0/frames-loaded.txt) on display 1, system CPU averaged 80.4%. Four of 50 searches exceeded 500 ms. Search p95 was **697.29 ms**, missing the target. The first useful CPU reading reached p95 of 549.97 ms. Filter, select and reverse PID sort reached p95 of 50.13, 18.04 and 19.24 ms respectively. The [loaded CPU sort](artifacts/v0.76.0/cpu-sort-loaded.txt) retained all 100 selections at p95 of 26.66 ms and mean system CPU of 80.6%.

The first [paired comparison](artifacts/v0.76.0/paired.txt) stopped on obstruction. The repeats on display 1 alternated launch order for 50 pairs each. In the loaded comparison each release was faster in 25 pairs. Both missed the 500 ms p95 target. The [recomputed timings](artifacts/v0.76.0/metrics.txt) include individual workload and sample counts.

| Typed search, ms | System CPU | 0.76 median / p95 / max | 0.75 median / p95 / max |
| --- | ---: | ---: | ---: |
| [Observed](artifacts/v0.76.0/paired-repeat.txt) | 44.5% | 211.93 / 354.39 / 388.35 | 234.15 / 374.84 / 483.68 |
| [Loaded](artifacts/v0.76.0/paired-loaded.txt) | 79.4% | 273.57 / 554.85 / 2,445.97 | 296.53 / 872.03 / 2,415.32 |

## Working set validation in 0.75

[Portable Windows app](dist/Pulse-0.75.0-win-x64.zip) | [Test kit](dist/Pulse-0.75.0-checks-win-x64.zip) | [Original plan](DEVELOPMENT.md#original-plan-status) | [Verification](artifacts/v0.75.0/verification.txt) | [Source](artifacts/v0.75.0/source.zip)

Pulse reads its own working set with Win32 immediately before and after the first native query. It accepts a positive native reading between those values, allowing the larger of 1 MiB or 5% of the higher reading for drift. If either reference is missing or the value fails the check, Pulse discards the batch and uses the compatibility collector. It retries after 30 seconds. Once the check passes, subsequent scans reuse that result.

The [comparison test](src/collect/benchmark.rs) now rechecks outliers by holding a handle to the same process instance across a fresh native query. Exited, inaccessible or replaced instances count as inconclusive. A repeated discrepancy fails the test. The report retains the original number of misses and the largest excess over tolerance without saving process names or IDs.

In the [120-round run](artifacts/v0.75.0/bracket_collectors.txt), 35,920 verified instances had readings for each counter across the three scans. All CPU times and transfer totals were within bounds. Seven working sets exceeded tolerance, by up to 19,316,122 bytes. All seven passed the immediate follow-up. No recheck was inconclusive.

A [16 MiB allocation](artifacts/v0.75.0/transient_working_set.txt) made and released between snapshots put the middle reading 15 MiB beyond tolerance. The follow-up matched, and a deliberately different creation time was inconclusive. All 20 [held-memory comparisons](artifacts/v0.75.0/held_working_set.txt) fell inside their brackets. This reproduces a possible explanation for the 0.74 outlier. The original process was never identified.

Run these from the source directory in PowerShell. The live comparison defaults to 10 rounds and accepts 10 through 3,600. The two controlled tests require 512 MiB of available memory.

```powershell
cargo test --release --locked working_set -- --ignored --nocapture --test-threads=1
$env:PULSE_BRACKET_ROUNDS = '120'
try { cargo test --release --locked bracket_collectors -- --ignored --nocapture }
finally { Remove-Item Env:PULSE_BRACKET_ROUNDS }
```

The [model suite](artifacts/v0.75.0/model.txt) passed 229 standard tests, 360 native layouts and three simulated two-hour runs. A [clean rebuild](artifacts/v0.75.0/verification.txt) produced the same executable code. All 22 [packaged desktop checks](artifacts/v0.75.0/desktop.txt) passed, including 1,120 live resize comparisons, selection safety, stalled startup, hung-window recovery and simulated suspend and resume.

### Visible timing on 0.75

All seven [field checks](artifacts/v0.75.0/field/commands.csv) completed on [Windows 11 build 26100.4351](artifacts/v0.75.0/field/environment.json) without elevation. The [display test](artifacts/v0.75.0/field/displays.txt) raised the disposable window once on arrival and released topmost placement before checking exposure. All ten moves and restores preserved selection and matched desktop pixels. Both displays were 1920 by 1080 at 96 DPI. The [accessibility client](artifacts/v0.75.0/uia.txt) identified the selected row by name and PID through MSAA and UI Automation.

Times below are p95 in milliseconds through a matching desktop frame, including repositioning and capture. The [ordinary run](artifacts/v0.75.0/field/frames.txt) averaged 45.7% CPU. Search exceeded the 250 ms idle threshold in this workload. An idle test is still needed. The [loaded run](artifacts/v0.75.0/field/frames-loaded.txt) averaged 80.0%, with 41 of 76 intervals in the requested range. All loaded p95 values met their limits. The slowest loaded search took 534.60 ms.

| Measurement | Trials per condition | Ordinary | Loaded | Loaded limit |
| --- | ---: | ---: | ---: | ---: |
| Launch through typed search | 50 | 268.91 | 383.59 | 500 |
| First positive CPU for busy PID | 50 | 409.95 | 485.12 | 1,500 |
| Filter | 100 | 34.13 | 48.88 | 100 |
| Select | 100 | 17.48 | 17.64 | 100 |
| Reverse PID sort | 100 | 17.47 | 17.23 | 100 |
| Live CPU sort | 100 | 17.45 | 17.95 | 100 |

The separate [ordinary CPU sort](artifacts/v0.75.0/field/cpu-sort.txt) averaged 40.6% system CPU and the [loaded CPU sort](artifacts/v0.75.0/field/cpu-sort-loaded.txt) averaged 79.4%. All 200 selections followed the busy instance. The [timing summary](artifacts/v0.75.0/metrics.txt) checks all 22 distributions against their raw observations. The [single launch](artifacts/v0.75.0/one-shot.txt) took 230.53 ms six hours after boot.

In a separate [alternating comparison](artifacts/v0.75.0/paired-launch.txt) at 14.1% CPU, each version ran 50 times. Typed search on 0.75 reached a median of 93.81 ms, p95 of 140.07 ms and maximum of 157.47 ms. On 0.74 those values were 93.58, 142.20 and 159.52 ms. The two samples are close.

### Fixed refresh cost on 0.75

The [short paired profile](artifacts/v0.75.0/profile.txt) reversed launch order across two 45-second intervals. With a one-second refresh, 0.75 averaged 12.82 and 11.78 CPU ms/s against 12.82 and 13.17 for 0.74. The working set check runs on the initial batch and leaves the regular sampling interval unchanged.

The [first visible trial](artifacts/v0.75.0/visible.txt) averaged 3.32 CPU ms/s through four minutes before the list was covered at second 287. The next attempts stopped [before measurement](artifacts/v0.75.0/visible-repeat.txt) and [at second 23](artifacts/v0.75.0/visible-final.txt). A [separate observer](artifacts/v0.75.0/observation-default.txt) recorded the full ten minutes without requiring exposure. It averaged 4.82 CPU ms/s and ended with 3.90 MiB private and a 16.18 MiB working set. All 600 exposure checks failed, so that run cannot establish visible performance. A [final strict trial](artifacts/v0.75.0/visible-corner.txt) changed only the starting position of the test window. It stopped on obstruction at second 94. The visible ten-minute target remains open.

## Selection across refreshes in 0.74

[Portable Windows app](dist/Pulse-0.74.0-win-x64.zip) · [Test kit](dist/Pulse-0.74.0-checks-win-x64.zip) · [Original plan](DEVELOPMENT.md#original-plan-status) · [Verification](artifacts/v0.74.0/verification.txt) · [Source](artifacts/v0.74.0/source.zip)

When Windows withholds a process creation time, another process can take the same PID and even have the same name. Pulse now keeps that selection only while sorting or filtering the current snapshot. A fresh snapshot clears the selection and explains why. Verified selections still follow their process across refreshes. The [regression test](artifacts/v0.74.0/identity.txt) covers List, Tree and Apps.

The [native list test](artifacts/v0.74.0/identity-ui.txt) verifies that Actions disappears with the selection. The [standard suite](artifacts/v0.74.0/standard-final.txt) passed 227 tests. The [model checks](artifacts/v0.74.0/model-verified.txt) covered 360 layouts and two-hour replays at 300, 1,000 and 5,000 rows. A [short worker check](artifacts/v0.74.0/worker.txt) observed six real child exits without reviving a selection. The mean interval across 30 steady readings was 1,000.012 ms.

In the [first collector comparison](artifacts/v0.74.0/model-final.txt), all 3,946 readings per counter fell within range. In the repeat, CPU and transfer totals stayed within range and one of 3,342 working sets fell outside the 5% or 1 MiB tolerance. A separate [controlled test](artifacts/v0.74.0/held-memory.txt) held 0, 4, 8 and 12 MiB of extra memory. All 20 Win32 readings fell between the two native readings. The live outlier remains unexplained. Run `cargo test --release --locked collect::benchmark::held_working_set -- --exact --ignored --nocapture` to repeat the control.

The [packaged desktop suite](artifacts/v0.74.0/desktop.txt) passed all 22 commands, including 1,120 live resize checks, hung-app recovery and simulated suspend and resume. The [accessibility client](artifacts/v0.74.0/uia.txt) checked the name and PID of the selected row through both MSAA and UI Automation. A [monitor move](artifacts/v0.74.0/field/displays.txt) stopped when display 1 was covered, so the [field run](artifacts/v0.74.0/field/commands.csv) reports incomplete.

### Visible timing on 0.74

The [test environment](artifacts/v0.74.0/field/environment.json) had 496 processes before testing. Timings are p95 milliseconds through a desktop pixel match on display 2, including capture and comparison. Each condition used 50 warm launches per startup measurement and 100 trials per live action. The observed condition was above idle. The loaded run spent 54 of 73 half-second intervals within 75–85% CPU.

| Workload | Typed search | First busy PID reading | Filter | Select | Reverse PID sort |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Observed, 20.0% CPU](artifacts/v0.74.0/field/frames.txt) | 183.26 | 289.31 | 34.72 | 18.37 | 18.25 |
| [Loaded, 80.1% CPU](artifacts/v0.74.0/field/frames-loaded.txt) | 264.70 | 407.71 | 48.40 | 18.23 | 18.41 |
| [Quieter repeat, 11.2% CPU](artifacts/v0.74.0/quieter.txt) | 142.11 | 259.05 | 34.63 | 17.97 | 17.90 |

The separate CPU sort kept the busy PID selected in [100 of 100 trials at 17.2% CPU](artifacts/v0.74.0/field/cpu-sort.txt) and [100 of 100 at 79.7% CPU](artifacts/v0.74.0/field/cpu-sort-loaded.txt). CPU sorting reached p95 of 17.98 and 33.86 ms respectively. The second test recorded 26 of 39 intervals in the requested load range.

After the endurance tests, the [quieter CPU sort repeat](artifacts/v0.74.0/quieter-sort.txt) passed another 100 selections at 12.1% CPU, with p95 of 17.95 ms. The [monitor retry](artifacts/v0.74.0/displays-repeat.txt) still found display 1 covered.

The [collector probe](artifacts/v0.74.0/field/collectors.txt) ran 100 rounds per available provider. Median wall time was 6.223 ms for native enumeration, 10.790 ms for Tool Help and 15.195 ms for Tool Help with counters. The basic query was unavailable. These timings exclude the UI and do not measure CPU time.

A text measurement cache had mixed results in [six alternating repaint comparisons](artifacts/v0.74.0/paint.txt) with 100 frames per pattern. The release omits the cache. An [early visibility trial](artifacts/v0.74.0/visible.txt) with an experimental executable stopped when the list was covered at second 126.

### Resource checks on 0.74

In the [visible ten-minute run](artifacts/v0.74.0/visible-final.txt), the unfiltered table refreshed every second and passed all 600 exposure checks. Desktop pixels matched after warm-up and at every minute. Pulse averaged **12.06 CPU ms/s** against a target of 5, with 11.80 in kernel mode. It ended with 441 rows, 4.20 MiB private, a 16.50 MiB working set and 162 handles. System CPU averaged 14.62%. The first part overlapped other tests. Point checks cannot exclude a brief obstruction between observations.

The [ten-minute endurance run](artifacts/v0.74.0/endurance.txt) overlapped desktop tests and periods of controlled CPU contention. Auto used variable scan intervals. The two held windows excluded a new process and found it after restore or simulated unlock. Zero CPU time reflects counter precision.

| Window | CPU ms/s | Private MiB at end | Working set MiB at end |
| --- | ---: | ---: | ---: |
| Auto | 3.98 | 4.19 | 15.49 |
| Full table every second | 15.21 | 3.98 | 15.32 |
| Minimized | 0.00 | 3.73 | 15.09 |
| Simulated lock | 0.00 | 3.70 | 14.98 |

The [GPU observer](artifacts/v0.74.0/gpu.txt) recorded 360 complete adapter intervals and no complete intervals attributable to the fixed-rate Pulse window. The [independent counter check](artifacts/v0.74.0/gpu-control.txt) detected a Direct3D control in 30 of 30 samples, with two advancing intervals. Windows exposed no engine or memory instances for Pulse. Its GPU cost remains unknown.

### Testing another Windows machine

Extract the test kit to a writable folder and run the [field check](tools/field-check.ps1) from that folder. Choose a clear monitor by its one-based number. The basic command records the environment, runs the included collector probe, checks accessibility, and times fresh launches and live interactions. It saves results for each command, including failures, under a new `artifacts\field-*` folder.

```powershell
powershell.exe -NoProfile -File .\tools\field-check.ps1 -Display 1
```

Add `-Loaded` on a dedicated test desktop for controlled CPU contention, `-Displays` for moves across monitors or `-VisibleCost` for a separate ten-minute check. Run [first launch](tools/first-launch.ps1) separately before any other checks after reboot. The [sleep observer](tools/session-check.ps1) uses Windows [interrupt time](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryinterrupttime) and [active time](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttime) to detect sleep or hibernation. It never requests either state. See the [test instructions](tools/Checks.txt) for parameters and limitations.

## Acceptance follow-up on 29 December 2026

[Original protocol](research.html#tests) · [Current checklist](DEVELOPMENT.md#original-plan-status) · [Updated tests](dist/Pulse-0.73.0-checks-20261229-win-x64.zip) · [Verification](artifacts/v0.73.0/20261229/verification.txt) · [Source](artifacts/v0.73.0/20261229/source.zip)

The test kit retains the original 0.73.0 release executable. The [updated diagnostic build](tools/startup-trace.ps1) times the system query, enumeration, deltas, publication, sorting and list drawing separately. Across [50 diagnostic launches](artifacts/v0.73.0/20261229/trace-final.txt), the median native query took 6.068 ms, counter deltas 0.043 ms, sorting 0.036 ms and list drawing 1.876 ms. Median publication time was below the one-microsecond reporting resolution. Launch through populated paint reached 390.019 ms at p95. The stages overlap.

The [first observation](artifacts/v0.73.0/20261229/first.txt) came more than two hours after Windows boot. The list populated in 85.76 ms and the filter painted in 100.23 ms. The search box was covered during pixel verification. Prior launches and file cache state were unknown. The [single-launch script](tools/first-launch.ps1) performs no warm-up and reads the executable digest after the measurement.

The [final desktop suite](artifacts/v0.73.0/20261229/desktop-checked.txt) passed 21 checks, including 1,120 live resize comparisons. The [first suite](artifacts/v0.73.0/20261229/desktop-final.txt) timed out opening the Not responding preset. The harness now waits for the menu to track input. The [second suite](artifacts/v0.73.0/20261229/desktop-repeat.txt) timed out opening Details in three setups. Those setups now use the Details command directly. The accessibility check continues to send Enter from the list. The logs do not establish which events caused the original timeouts.

### Warm launches and live interactions

The table gives p95 milliseconds through a matching desktop frame on display 2. Each condition used 50 fresh launches for typed search, 50 for the first positive CPU reading on a known busy PID and 100 trials per live action. Measurements include window placement when needed, capture and comparison. The logs include individual times, medians and maxima.

| Workload | Typed search | Busy PID | Filter | Select | Reverse PID sort |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Observed, 15.3% CPU](artifacts/v0.73.0/20261229/frames-ordinary.txt) | 140.46 | 271.71 | 35.10 | 18.73 | 18.00 |
| [Loaded, 79.4% CPU](artifacts/v0.73.0/20261229/frames-loaded-repeat.txt) | 205.83 | 352.63 | 34.49 | 18.14 | 17.43 |

The loaded repeat met all five limits, with 61 of 70 intervals within 75–85% CPU. The observed workload was above idle. An [interrupted loaded run](artifacts/v0.73.0/20261229/frames-loaded-final.txt) completed both launch tests before the search box became obscured during interactions.

### Keeping a busy process selected

The [CPU sorting test](tools/frame-timing.ps1) scrolls a live table, filters to the test host, selects the result, restores the full table, scrolls and reverses CPU order. It then narrows the filter to the same busy PID and checks that selection and actions survived. Every 25th trial keeps the selection across a sampling deadline. The table shows p95 milliseconds through a desktop pixel match over 100 trials per condition on display 2.

| Workload | Exact PID filter | Selection | CPU sort | Correct selections |
| --- | ---: | ---: | ---: | ---: |
| [Observed, 23.2% CPU](artifacts/v0.73.0/20261229/cpu-frames2.txt) | 34.19 | 17.08 | 17.40 | 100/100 |
| [Loaded, 80.1% CPU](artifacts/v0.73.0/20261229/cpu-loaded.txt) | 33.73 | 17.82 | 18.16 | 100/100 |

The loaded test recorded 25 of 33 half-second intervals within 75–85%. Both tests met the interaction limits. The ordinary workload was above idle. An [earlier attempt](artifacts/v0.73.0/20261229/cpu-frames.txt) stopped on a covered list. The [accessibility check](artifacts/v0.73.0/20261229/msaa-final.txt) confirmed the selected item, name, PID and three counter labels through Microsoft Active Accessibility. It cannot certify speech output.

The [native UI Automation client](tools/SelectionProbe.cpp) also [verified the name and exact PID cell](artifacts/v0.73.0/20261229/uia-checked.txt) on the single selected item. Run `powershell.exe -NoProfile -File tools/accessibility.ps1 -NativeUIA -Exe dist/Pulse.exe` from an x64 Visual Studio developer shell. The standard desktop suite needs no C++ compiler.

### Collector coverage at one second

Run each command separately so each collector gets a fresh test host. Each runs for two minutes and reports row observations, cumulative thread CPU time including checks, elapsed scan times and test-host resources. A process needs two consecutive readings to have a CPU rate.

```powershell
cargo test --offline --locked --release collect::benchmark::fixed_rate_native -- --exact --ignored --nocapture
cargo test --offline --locked --release collect::benchmark::fixed_rate_win32 -- --exact --ignored --nocapture
```

| Collector | Verified / observed | CPU and working set | CPU ms/s | Scan p95 ms | Peak private bytes | Peak handles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Native](artifacts/v0.73.0/20261229/collector-native.txt) | 43,505 / 43,505 | 42,377 | 14.061 | 12.601 | 2,854,912 | 118 |
| [Win32](artifacts/v0.73.0/20261229/collector-win32.txt) | 26,626 / 45,850 | 25,510 | 19.918 | 31.214 | 2,367,488 | 118 |

These are separate runs with changing system activity. The [bracket checks](artifacts/v0.73.0/20261229/model-final.txt) found no violations in 1,767 comparisons each for CPU time, transfer totals and working set. All 225 standard tests, the three replay sizes and 360 layouts passed.

The [ten-minute GPU probe](artifacts/v0.73.0/20261229/gpu.txt) obtained 600 complete adapter intervals and no complete Pulse intervals. An [independent performance-counter check](artifacts/v0.73.0/20261229/gpu-control.txt) found engine and memory instances in all 30 readings for a Direct3D control, with advancement in three intervals. Pulse had no instances in those readings. Process GPU use remains unknown.

## Fixed refresh timing in 0.73

[Portable app](dist/Pulse-0.73.0-win-x64.zip) · [Validation kit](dist/Pulse-0.73.0-checks-win-x64.zip) · [Verification log](artifacts/v0.73.0/verification.txt) · [Source archive](artifacts/v0.73.0/source.zip)

The one- and five-second modes now schedule the next scan from the previous deadline when Windows wakes the worker up to 50 ms late. This prevents small delays accumulating over a long run. A larger delay resets the schedule. A scan that leaves less than 50 ms before the next deadline gets a full interval after completion. The first CPU reading still uses two samples separated by a shorter interval. Pulse computes rates from the actual sample times.

The [model suite](artifacts/v0.73.0/model.txt) passed 225 standard tests, an accelerated two-hour replay at three table sizes, 360 scaled layouts and 4,709 comparisons each for CPU time, transfer totals and working set. The [repeat](artifacts/v0.73.0/model-final.txt) passed with 3,751 comparisons per counter. The [package checks](artifacts/v0.73.0/packages-final.txt) verified all 44 validation files. The portable ZIP is 510,303 bytes compressed and 1,020,203 bytes unpacked.

Two release-mode test hosts ran the same [timing probe](artifacts/v0.73.0/cadence/probe.rs) concurrently, starting 450 ms apart. They timed 600 intervals between full process scan starts after the initial CPU pair. The desktop was locked. These workers ran without the window or its session controls.

| Worker | Elapsed for 600 intervals | Accumulated delay | p95 interval | Longest interval |
| --- | ---: | ---: | ---: | ---: |
| [0.72.0](artifacts/v0.73.0/cadence-0.txt) | 605.792 s | 5.792 s | 1,019.77 ms | 1,126.89 ms |
| [0.73.0](artifacts/v0.73.0/cadence-1.txt) | 600.114 s | 0.114 s | 1,011.84 ms | 1,048.16 ms |

The [two-hour worker run](artifacts/v0.73.0/worker-live.txt) observed 240 real child exits with no revived identities and 7,202 snapshots in 7,200.5 seconds. After the initial pair, 7,200 scan intervals averaged 1,000.052 ms, with a p95 of 1,010.278 ms and a maximum of 1,110.976 ms. Every five-minute checkpoint showed 134 handles. The test host ended at 4.44 MiB private.

The [packaged app launched during a physical lock](artifacts/v0.73.0/locked.txt) averaged 0.0258 CPU ms/s over 605.94 seconds. The [observer](artifacts/v0.73.0/LockedStartup.cs) checked the filtered list 597 times. It never contained a child launched after the lock. The session stayed locked for this observation, so it measured only the held state.

The [desktop suite](artifacts/v0.73.0/desktop.txt) passed all 21 checks at 120 DPI, including 1,120 live resize comparisons. Windows reported [Remote Desktop on one 1920 × 1200 display](artifacts/v0.73.0/session-type.txt). Across 50 launches, p95 through the typed filter was 184.6 ms and the first positive CPU result for a busy process took 416.3 ms. Across 100 live trials, p95 was 16.29 ms for filtering, 6.93 ms for selecting and 7.26 ms for reversing PID order. These timings end at Win32 painting and exclude transmission to the remote client.

The [ten-minute run](artifacts/v0.73.0/endurance.txt) measured four concurrent instances with desktop CPU between 14.8% and 30.8% across the one-minute intervals. The fixed table ended with 562 rows. Its 11.64 kernel CPU ms/s alone exceeded the 5 ms/s budget. Auto varies its scan interval. The [separate pixel check](artifacts/v0.73.0/visible-cost.txt) could not see the list at startup, so the ten-minute run establishes window state and resource use only.

| Refresh or state | CPU ms/s | Private MiB | Working set MiB |
| --- | ---: | ---: | ---: |
| Every second | 13.20 | 4.36 | 16.51 |
| Auto | 3.44 | 4.12 | 16.24 |
| Minimized | 0.00 | 3.69 | 15.50 |
| Simulated lock | 0.00 | 3.67 | 15.52 |

Zero readings are subject to timer resolution. Both held instances excluded a later process and detected it on restore or simulated unlock. The [strict](artifacts/v0.73.0/churn-strict.txt) and [wait-enabled](artifacts/v0.73.0/churn-quick.txt) quick checks each completed six child lifetimes without stale selection. An [earlier wait](artifacts/v0.73.0/churn-live.txt) stopped before launch when Windows returned an unknown or disconnected state. The updated wait mode excludes those intervals under the same cumulative limit as locks.

The [resumed desktop run](artifacts/v0.73.0/churn-repeat.txt) completed 240 starts, selections and exits in a single window without a stale selection or action. The 7,280.7 seconds of wall time included 7,200 active seconds and 80.7 seconds excluded across two [Remote Desktop disconnects](artifacts/v0.73.0/rdp.txt). The five-minute handle counts were 172 through cycle 80, 176 from cycles 90 through 190 and 208 from cycles 200 through 240. The last increase occurred well after the reconnects. Pulse ended at 4.97 MiB private.

The [strict desktop trial](artifacts/v0.73.0/strict-long.txt) records uninterrupted time separately. Its [observer](artifacts/v0.73.0/strict-observe.txt) tracks handle, thread and module counts for the test window. Use the final status in the [verification record](artifacts/v0.73.0/verification.txt) when evaluating this trial.

The [clean build](artifacts/v0.73.0/clean-binaries.txt) reproduced the release and diagnostic machine code. Each file differed in 24 bytes confined to timestamps and the CodeView identifier. The [clean model run](artifacts/v0.73.0/clean-model.txt) passed 225 standard tests, with 3,799 comparisons per counter.

## Visible desktop tests on 28 December 2026

[Portable app](dist/Pulse-0.72.0-win-x64.zip) · [Updated validation kit](dist/Pulse-0.72.0-checks-20261228-win-x64.zip) · [Verification log](artifacts/v0.72.0/20261228/verification.txt) · [Source including tests](artifacts/v0.72.0/20261228/source.zip)

The app and diagnostic executable are the original 0.72.0 binaries. The new [frame test](tools/frame-timing.ps1) compares the painted search box and visible process name and PID cells with desktop pixels. It includes capture, comparison and any move to the requested display. It records durations only. The results are upper bounds for the observed desktop matches and exclude physical monitor scanout.

The table gives p95 milliseconds from 50 launches per startup probe and 100 live trials per action. Both runs used the unobstructed 1920 × 1080 display at 96 DPI. The [quieter run](artifacts/v0.72.0/20261228/validated-frames-quiet.txt) averaged 9.8% system CPU. The [loaded run](artifacts/v0.72.0/20261228/validated-frames-loaded.txt) averaged 79.9%, with 66 of 72 intervals between 75% and 85%.

| Probe | Quieter run | Idle target | Loaded run | Loaded target |
|---|---:|---:|---:|---:|
| Launch through typed search | 165.25 | 250 | 209.93 | 500 |
| First positive busy-process CPU reading | 262.60 | 750 | 246.78 | 1,500 |
| Live filter | 49.87 | 50 | 35.94 | 100 |
| Select a row | 17.88 | 50 | 18.24 | 100 |
| Reverse PID order | 19.35 | 50 | 18.11 | 100 |

Both runs met the numerical p95 limits. Loaded launch 41 took 2,388 ms, including 2,203.82 ms before the process-start call returned. An [earlier run at 82.3%](artifacts/v0.72.0/20261228/frame-loaded.txt) missed the loaded search limit at 544.28 ms. In a separate [diagnostic run](artifacts/v0.72.0/20261228/trace-summary.txt), 11 of 50 launches exceeded 500 ms before the Rust entry point. The launch tail varies with system activity. Suppressing the opening animation did not improve p95 in either the [ordinary](artifacts/v0.72.0/20261228/pair-ordinary.txt) or [loaded](artifacts/v0.72.0/20261228/pair-loaded.txt) paired comparison. That experiment stayed out of the app.

The [model checks](artifacts/v0.72.0/20261228/model.txt) passed 223 standard tests, 360 scaled layouts and 4,510 comparisons per counter. The [desktop repeat](artifacts/v0.72.0/20261228/kit-desktop.txt) passed all 21 checks, including 1,120 live resize comparisons. The [first run](artifacts/v0.72.0/20261228/desktop.txt) reported a paint inspection error and a timeout opening Go to. The harness now identifies individual controls in paint failures and waits for the parent popup to track input. Three isolated paint checks and three menu checks passed. The original paint error did not reproduce.

The [display test](artifacts/v0.72.0/20261228/display-third.txt) preserved selection across 20 moves and restores. Both screens had 96 DPI. Other trials stopped when a [covered search box](artifacts/v0.72.0/20261228/kit-display.txt) prevented a pixel comparison. The frame probe accepts a display index so it can use an unobstructed monitor. No system display settings changed.

The [PID-only comparison](artifacts/v0.72.0/20261228/collectors.txt) averaged 19.14 CPU ms per enumeration before reading any per-process counters. The current native query used 11.59 CPU ms and the full native path used 12.89 CPU ms across 120 trials each. The [eight-process watchlist](artifacts/v0.72.0/20261228/watchlist.txt) averaged 1.85 CPU ms/s over ten minutes. It tracks fixed identities and does not discover new processes.

The [quieter fixed-rate profile](artifacts/v0.72.0/20261228/soak.txt) averaged 12.89 CPU ms/s over 601.2 seconds, including 12.27 in the kernel. Pulse ended with 520 rows and 4.17 MiB private. [Concurrent CPU load](artifacts/v0.72.0/20261228/soak-load.txt) averaged approximately 6.32%. The profiler verified the window state and list mode. Other windows could cover the app. A stricter [visible-table check](artifacts/v0.72.0/20261228/stability.txt) measured 9.11 CPU ms/s over the first minute and stopped at the second checkpoint when it could no longer see the list. Neither result meets the 5 CPU ms/s target.

The [isolated native benchmark](artifacts/v0.72.0/20261228/native.txt) ran 600 queries at one-second intervals while Windows was locked and [system CPU](artifacts/v0.72.0/20261228/native-load.txt) averaged 5.19%. Both the thread and process counters accumulated 14.948 CPU ms per query. Median elapsed time per call was 8.916 ms. The two measurements use different clocks and aggregation. The CPU budget uses the accumulated processor time. The model verified 565 rows before the timed loop and 557 afterward.

The [second desktop churn trial](artifacts/v0.72.0/20261228/churn.txt) stopped on lock during cycle 82. The [repeat after unlock](artifacts/v0.72.0/20261228/churn-unlocked.txt) completed 192 cycles before another lock interrupted cycle 193. At the last checkpoint, 5,704 seconds and 190 cycles into the run, Pulse used 4.95 MiB private and 172 handles. All five-minute checkpoints showed 172 handles. One fixture took 5,115 ms to start. These separate trials cannot establish two uninterrupted hours of desktop operation. The two-hour worker test below covers process identity and exit handling without Win32 controls.

The [physical lock and resume check](artifacts/v0.72.0/20261228/session.txt) passed. Over 1,046.1 seconds the already-open instance used 0.015 CPU ms/s and the instance launched during lock used 0.030 CPU ms/s. Neither showed the new fixture while locked. Both found it on physical unlock. This verifies the actual transition that the previous observation missed.

The [graphics test](artifacts/v0.72.0/20261228/gpu.txt) obtained complete adapter-wide readings in all 600 intervals. No interval had complete process-specific counters. Pulse GPU use remains unknown. Run `powershell.exe -NoProfile -File .\tools\gpu-cost.ps1 -Exe .\dist\Pulse.exe` from a source checkout with Rust to repeat the measurement.

## Session changes and memory graph updates in 0.72

[Portable Windows x64 ZIP](dist/Pulse-0.72.0-win-x64.zip) · [Validation kit](dist/Pulse-0.72.0-checks-win-x64.zip) · [Verification log](artifacts/v0.72.0/verification.txt) · [Source archive](artifacts/v0.72.0/source.zip)

Pulse handles lock, disconnect, suspend and minimize independently. A background query checks for a session that was already locked or disconnected when Pulse opened. A later Windows notification takes precedence over that query. After resume, Pulse discards process snapshots and graph readings started before the pause ended.

The overview still samples physical memory on each scheduled tick. A flat chart can keep its pixels if its height, endpoints, percentage and free-memory label all match. Gaps, slopes and missing readings request a repaint.

The [session fixture](artifacts/v0.72.0/sampling.txt) sent four overlapping notifications to the test window. It kept a new process out of the list until the last hold cleared, checking each condition as the last one released. The [startup query](artifacts/v0.72.0/session-state.txt) read the actual connected, unlocked state. The [five-second test](artifacts/v0.72.0/session-simulated.txt) simulated a lock and verified a fresh list on return.

During the [first physical Windows lock](artifacts/v0.72.0/session-observe.txt), both copies excluded a newly launched process for 4,652.2 seconds. The copy open before the lock used 0.027 CPU ms/s. The copy started while locked used 0.040 CPU ms/s. Both met the 0.5 ms/s limit. The observer checked the filtered list each second. Windows stayed locked until the timeout and through a [second observation](artifacts/v0.72.0/late-observe.txt) of 2,850.5 seconds. The [28 December repeat](artifacts/v0.72.0/20261228/session.txt) verified physical resume.

For a real lock test, run `powershell.exe -NoProfile -File .\tools\session-check.ps1 -Exe .\Pulse.exe` from the extracted kit on a separate test desktop. Start unlocked, lock normally for at least 11 minutes and unlock before the 30-minute timeout. The script compares a running copy with one launched during the lock. A short lock or missing unlock is reported as incomplete. The script cannot lock the desktop or prevent sleep. Use `-Simulate` for the short fixture test.

### Measurements on Windows 11 Pro 24H2, build 26100.4351

The [model suite](artifacts/v0.72.0/model.txt) passed 223 standard tests, an accelerated two-hour replay at 300, 1,000 and 5,000 rows, 360 scaled layouts and 4,591 checks each for CPU time, transfer totals and working set. All three counters stayed within their test limits. The [13 optional checks](artifacts/v0.72.0/optional.txt) also passed. They cover local signature verification, live GPU and network queries, row reuse and model profiling.

These are p95 times in milliseconds through Win32 painting. Each column covers 50 launches per startup probe and 100 live interactions per action. The [ordinary run](artifacts/v0.72.0/Timing.txt) averaged 35.1% CPU. In the [loaded run](artifacts/v0.72.0/Loaded.txt), 47 of 79 half-second intervals were within 75–85% and the mean was 80.0%. The measurements exclude physical presentation latency.

| Probe | Ordinary workload | Loaded | Loaded limit |
|---|---:|---:|---:|
| Launch through typed search | 260.4 | 181.7 | 500 |
| First positive CPU reading for a busy PID | 297.2 | 590.6 | 1,500 |
| Filter live rows | 13.52 | 14.13 | 100 |
| Select a live row | 7.62 | 8.10 | 100 |
| Reverse PID order | 9.86 | 9.36 | 100 |

The [full desktop repeat](artifacts/v0.72.0/desktop-final.txt) passed all 21 checks, including 1,120 live resize comparisons, two graph comparisons against full repaints and the four interruption cases. The [first run](artifacts/v0.72.0/desktop-full.txt) timed out on F3 navigation and a tray menu. A [quick run](artifacts/v0.72.0/quick-final.txt) passed both and timed out opening Details in the accessibility probe. The harness now checks mouse capture, modifiers, menu tracking, row selection and focus before sending the relevant input. The original timeouts remain unchanged. The logs do not establish a single cause.

The [first live desktop churn run](artifacts/v0.72.0/churn-live.txt) completed 80 child-process cycles in 2,401 seconds. At that checkpoint Pulse used 4.39 MiB of private memory and 184 handles. Windows locked during cycle 81. The harness stopped because the list pauses on lock. An uninterrupted two-hour desktop result remains open.

The [two-hour worker test](artifacts/v0.72.0/worker-live.txt) ran the production collector, filtering and identity lookup without a window. Across 7,142 snapshots in 7,200.4 seconds it found 240 real child processes by PID and creation time, verified each exit and never matched an exited identity again. The test host ended at 4.09 MiB private and 128 handles. Every five-minute checkpoint showed 128 handles. This test excludes Win32 controls and painting.

The original ordinary timing trial ran above idle. See the [28 December follow-up](#visible-desktop-tests-on-28-december-2026) for the quieter run and external desktop measurements. First launch after reboot, process GPU cost, physical sleep, mixed-DPI displays, Remote Desktop, Narrator, other hardware and Windows builds, and matched trials with participants and competing tools remain open. The recovery tests used fixtures only.

### Ten-minute resource measurements

The [side-by-side run](artifacts/v0.72.0/endurance.txt) measured 15.9–43.2% total CPU across the one-minute intervals. The fixed table ended with 616 rows. Its 17.11 kernel CPU ms/s accounted for most of the 18.07 total. It met the 25 MiB private-memory target and exceeded the 5 CPU ms/s target. Auto uses variable scan intervals. The minimized and simulated-lock copies excluded a new process and detected it after resume. Zero CPU time is subject to clock resolution.

| Mode | CPU ms/s | Private MiB at end | Working set MiB at end |
|---|---:|---:|---:|
| Foreground Auto | 4.90 | 4.69 | 16.24 |
| Full table every second | 18.07 | 4.70 | 16.30 |
| Minimized | 0.00 | 3.89 | 14.60 |
| Simulated lock | 0.00 | 3.89 | 14.43 |
| 0.71 foreground Auto | 5.29 | 4.43 | 16.26 |

Two [three-minute Auto comparisons](artifacts/v0.72.0/auto-reversed.txt) reversed launch order. Pulse 0.72 used 4.95 and 4.86 CPU ms/s against 4.43 and 5.03 on 0.71. The direction varied between rounds. Windows locked during the later [fixed-rate comparison](artifacts/v0.72.0/live-reversed.txt), invalidating it. A copy of 0.72 started during the lock correctly held its list. The [updated profiler](artifacts/v0.72.0/lock-guard.txt) refuses a locked desktop.

The [collector comparison](artifacts/v0.72.0/collectors.txt) returned verified timing and memory for all 640 rows in the initial native scan and 475 of 638 rows through Tool Help. The native query averaged 15.05 CPU ms in the rotating benchmark. A [processor comparison](artifacts/v0.72.0/core-probe.txt) ran the query 240 times per condition. Even the faster processor class averaged 8.98 CPU ms. Only the benchmark thread changed affinity. Pulse leaves scheduling to Windows.

A [ten-minute native benchmark](artifacts/v0.72.0/native-cumulative.txt) issued one query every second while the workstation was locked. Both the calling thread and test process accrued 14.974 CPU ms per query over 600 calls. Elapsed time per call had a median of 11.840 ms and p95 of 14.229 ms. The benchmark parsed 622 rows before timing and 574 afterward. It excluded parsing and painting from the timed loop. The [first attempt](artifacts/v0.72.0/native-1hz.txt) summed CPU counter changes within individual calls and reported 1.484 ms per query. That method misses charges between readings. Use the cumulative result for the cost at 1 Hz.

The [portable build](artifacts/v0.72.0/packages.txt) contains 1,019,691 bytes unpacked and 510,182 bytes compressed. All 39 entries in the validation kit were checked. The packages use the same release and diagnostic executables as the tests. A [comparison with a rebuild](artifacts/v0.72.0/binaries.txt) found identical machine code. Only the executable timestamps and debug identifiers differed.

## First CPU reading and watchlist updates in 0.71

[Portable Windows x64 ZIP](dist/Pulse-0.71.0-win-x64.zip) · [Validation kit](dist/Pulse-0.71.0-checks-win-x64.zip) · [Verification log](artifacts/v0.71.0/verification.txt) · [Source archive](artifacts/v0.71.0/source.zip)

The first CPU result still requires two valid samples. Pulse requests the second scan sooner and leaves at least 50 ms after a slow initial scan. In a watchlist with active and idle processes, a moving row now repaints with the live totals. The totals include every live row. The first reading, a resume or an exit refreshes the whole watchlist. The Windows page handles Enter according to the control that received the key, even when focus moves during a restore.

The desktop tests now wait for the fixture to acknowledge its thread changes and for native menus and dialogs to finish closing. Launch measurements record when the process start call returns, when the test first observes the visible Pulse window, when the rows respond and when the typed search finishes painting. All four checkpoints use the same clock within each launch. The window probe checks the Pulse window class and the new process ID. This change limits comparisons with older probes that searched all desktop windows.

### Results on Windows 11 Pro 24H2, build 26100.4351

The [full packaged desktop suite](artifacts/v0.71.0/desktop-full.txt) passed uninterrupted, including 1,120 live resize checks, Details, thread reordering, document restoration and confirmation of a targeted close. The [first run from source](artifacts/v0.71.0/desktop-first.txt) timed out closing during the two-second startup stall. Its log did not distinguish launch delay from shutdown delay. The packaged run posted Close at 317 ms and observed exit 45 ms later. Both runs used the same release and diagnostic binaries. The original cause remains uncertain.

These are Win32 paint timings in milliseconds from the full packaged run with other tests running. Desktop composition and monitor latency are excluded. The [per-launch readings](artifacts/v0.71.0/desktop-stages.csv) show four searches over 250 ms. In the slowest launch, the process start call alone took 471.38 ms. The rows responded at 709.48 ms and typing through search results took another 25.84 ms.

| Probe | Trials | Median | p95 | Maximum |
|---|---:|---:|---:|---:|
| Launch through typed search | 50 | 138.2 | 284.8 | 735.3 |
| First positive CPU reading for a busy PID | 50 | 222.7 | 310.5 | 366.2 |
| Filter live rows | 100 | 10.92 | 37.42 | 68.88 |
| Select a live row | 100 | 6.59 | 18.37 | 69.36 |
| Reverse PID order | 100 | 6.78 | 18.27 | 42.30 |

The [quick desktop repeat](artifacts/v0.71.0/desktop-quick.txt) also passed. The two desktop runs exercised thread changes, Details and the window actions together without increasing their deadlines.

### Separate timing runs

The [observed workload](artifacts/v0.71.0/Timing.txt) averaged 34.0% total CPU, too busy to establish an idle result. The [loaded run](artifacts/v0.71.0/Loaded.txt) averaged 79.6% with 51 of 81 half-second intervals inside the 75–85% band. Each run measured 50 launches per startup probe and 100 interactions per action with live updates. The table shows p95 times in milliseconds. All five loaded results met the proposed timing limits on this machine.

| Probe | Observed workload | Loaded | Loaded limit |
|---|---:|---:|---:|
| Launch through typed search | 141.2 | 258.4 | 500 |
| First positive CPU reading for a busy PID | 252.5 | 329.7 | 1,500 |
| Filter live rows | 8.33 | 13.77 | 100 |
| Select a live row | 6.92 | 8.54 | 100 |
| Reverse PID order | 8.34 | 9.73 | 100 |

The [first load attempt](artifacts/v0.71.0/Loaded-first.txt) averaged 54.1% and never reached the target band. A single busy PID reading took 5,091 ms. The cause is unknown. The final harness distributes its low-priority workers across separate logical processors and leaves Pulse scheduling unchanged. Its slowest busy PID reading was 383 ms. The logs include individual samples, medians and maxima.

### Resource cost and correctness

The [ten-minute run](artifacts/v0.71.0/endurance.txt) included five concurrent instances and overlapped other checks. One-minute desktop CPU averages ranged from 29.0% to 63.2% on 32 logical processors with the High performance power plan. The minimized and simulated-lock instances excluded a new process and detected it after resume. Zero CPU time is subject to timer resolution. The lock notification went to one test window.

| Mode | CPU ms/s | Private MiB at end | Working set MiB at end |
|---|---:|---:|---:|
| Foreground Auto | 5.99 | 4.52 | 14.75 |
| Full table every second | 22.03 | 4.61 | 14.79 |
| Minimized | 0.00 | 4.00 | 12.11 |
| Simulated lock | 0.00 | 3.81 | 12.96 |
| 0.70 foreground Auto | 5.62 | 4.45 | 15.84 |

The full table ended with 610 rows. It spent 20.26 CPU ms/s in kernel mode. Both foreground modes exceeded the 5 ms/s target. The [collector profile](artifacts/v0.71.0/collectors-final.txt) measured 12.30 ms of calling-thread CPU per native query over 108 scans. The separate [100-round probe](artifacts/v0.71.0/snapshot-summary.txt) measured median wall times of 9.08 ms for native enumeration and 20.27 ms for Tool Help with counters. Tool Help obtained both counters for 72.02% of entries. The basic process query was unavailable on this build.

The [final model suite](artifacts/v0.71.0/model-final.txt) passed 220 standard tests, an accelerated two-hour replay at 300, 1,000 and 5,000 rows, 360 scaled layouts and 4,664 comparisons for each counter. The [first comparison](artifacts/v0.71.0/model.txt) found two working sets outside tolerance among 4,756 instances. Neither the [repeat](artifacts/v0.71.0/counters-repeat.txt) nor the final run found any. CPU and transfer totals stayed within their brackets on all three runs.

The [short live churn test](artifacts/v0.71.0/churn.txt) passed six child starts and exits in 30 seconds. The [two-hour live test](artifacts/v0.71.0/churn-live.txt) reached 160 confirmed cycles in 80 minutes with 5.10 MiB private and 174 handles. It subsequently timed out waiting for a new child in the list. Windows reported a locked session shortly afterward. Pulse suspends sampling on lock, but the original log cannot establish when the lock began. The [updated harness](artifacts/v0.71.0/churn-lock-check.txt) detected the lock at startup and stopped before opening Pulse. The two-hour live test remains incomplete on 0.71. The last completed two-hour live run was on 0.68.

The [eight-process watchlist](artifacts/v0.71.0/watchlist.txt) used 0.73 CPU ms/s over ten minutes with idle children. Private memory stayed at 2.32 MiB. A separate burst on one child changed the active row and total. Both matched a full repaint after the child returned to idle. The test also covered process exit, selection and filter restoration. This timing excludes the burst and covers a fixed set of processes.

The unsigned portable archive is 521,325 bytes compressed and 1,017,131 bytes unpacked, including the guide, license and notices. Packaging checks the 3 MiB unpacked limit. The [kit build](artifacts/v0.71.0/packages.txt) verified all 38 entries against the staged files.

## Monitor rendering and recovery trials in 0.70

[Portable Windows x64 ZIP](dist/Pulse-0.70.0-win-x64.zip) · [Executable](artifacts/v0.70.0/Pulse.exe) · [Validation kit](dist/Pulse-0.70.0-checks-win-x64.zip) · [Verification log](artifacts/v0.70.0/verification.txt) · [Source archive](artifacts/v0.70.0/source.zip)

The [watchlist](artifacts/v0.70.0/watchlist.png) continues sampling every second. When all live rows are idle, Pulse checks memory, handle counts and the endpoints of each flat CPU chart before deciding whether to redraw. Movement, a missing baseline, a gap or an exit requests a repaint. Regular monitor updates leave the sidebar alone. The window can reuse one drawing surface of up to 1,048,576 pixels. Layout changes, minimization and display changes discard it.

### Idle watchlist comparison

The packaged 0.69 and 0.70 builds watched the same eight idle children side by side. The [comparison script](tools/compare-watches.ps1) filled both charts for 65 seconds, timed 120 seconds and then closed one child through its input pipe. Both windows detected the exit. CPU time fell from 4.817 to 0.651 ms/s in this run, about 86%. Private memory at the end was 2.24 and 2.21 MiB respectively. A 60-second repeat measured 5.988 ms/s on 0.69 and 2.604 ms/s on 0.70. Both detected the exit again. Active rows and moving charts still need updates.

### Ten minutes on this PC

These observations came from five simultaneous instances during other testing. The desktop averaged 27.3% to 54.4% total CPU in one-minute intervals. Auto used foreground policy. The lock fixture received a session notification while the desktop stayed unlocked. CPU values sum kernel and user time. The memory columns show MiB at the end.

| Mode | CPU ms/s | Private | Working set |
|---|---:|---:|---:|
| Eight watched processes, every second | 1.12 | 2.31 | 5.07 |
| Auto | 5.39 | 4.66 | 7.64 |
| Full table, every second | 20.62 | 4.55 | 8.35 |
| Minimized | 0.00 | 3.82 | 3.61 |
| Simulated lock | 0.00 | 3.80 | 3.05 |

Zero reflects timer resolution. Both held windows excluded a new process until resume. The full table ended with 704 rows and used 19.24 ms/s of kernel time. In a separate profile with 561 rows the native Windows query alone averaged 7.812 ms of CPU time. The remaining collectors tested were slower or provided less coverage. Auto and the full table both exceeded 5 ms/s. The watchlist covers a fixed set of processes and cannot measure full-table discovery.

The ten-minute run started before moving a test module to the end of its file to satisfy Clippy. The measurement executable and the final package have identical machine code sections. They differ in 26 bytes of the PE header and read-only data, including source line references. The verification log includes both hashes. The side-by-side measurements and the desktop suite used the packaged executable.

### Responsiveness and validation

The following measurements used the final extracted kit on Windows 11 build 26100 with 32 logical processors. Times end when Win32 control painting finishes and exclude desktop composition.

| Probe | Trials | Median | p95 | Maximum |
|---|---:|---:|---:|---:|
| Launch through typed search results | 50 | 132.3 ms | 442.8 ms | 738.5 ms |
| First positive CPU reading for a busy process | 50 | 330.3 ms | 509.1 ms | 2019.6 ms |
| Filter live rows | 100 | 8.35 ms | 14.94 ms | 30.98 ms |
| Select a live row | 100 | 4.84 ms | 10.21 ms | 25.64 ms |
| Reverse PID order | 100 | 4.57 ms | 11.24 ms | 20.69 ms |

Startup performance varied. The [first run](artifacts/v0.70.0/desktop-first.txt) measured 1,006.5 ms at p95 for a warm launch through search. Alternating 50 launches per build yielded 171.6 ms median and 545.8 ms p95 on 0.70, against 184.7 and 330.0 ms on 0.69. Neither reached the 250 ms target in that comparison. A separate 30-launch diagnostic run reached the first populated paint in 89.44 ms median and 123.81 ms p95. Its first scan took 10.43 ms median and overlapped UI creation. It measured an earlier checkpoint and did not reproduce the longer delays.

The model suite passed 219 standard tests, an accelerated two-hour replay at three process counts, 360 scaled layouts and 5,024 counter comparisons with no out-of-range readings. All 1,120 live resize checks passed. The [full suite](artifacts/v0.70.0/desktop-final.txt) recorded two timeouts. One test child missed its thread creation acknowledgment and the Windows test missed a restore. Both passed in isolation on the same kit. The [shorter suite](artifacts/v0.70.0/desktop-quick.txt) passed smoke but timed out opening Details and the window close confirmation. Both passed in isolation afterward. Neither suite had an uninterrupted pass. The precise causes remain uncertain. The runner now continues through independent checks while preserving each failure and returning a failing exit code if any test fails.

The [recovery practice tool](tools/recovery.ps1) now creates fresh disposable windows for the three study tasks and rotates tool order across participants. The self-check validates its fixtures and scoring. No participant results were collected. Human comparisons, other hardware and Windows versions, cold boot, controlled stress, sleep, physical lock, display changes, Remote Desktop and Narrator remain open in the [research protocol](research.html#tests). The development build is unsigned.

## Watching pinned processes in 0.69

[Portable Windows x64 ZIP](dist/Pulse-0.69.0-win-x64.zip) · [Executable](artifacts/v0.69.0/Pulse.exe) · [Validation kit](dist/Pulse-0.69.0-checks-win-x64.zip) · [Verification log](artifacts/v0.69.0/verification.txt) · [Source archive](artifacts/v0.69.0/source.zip)

Use **Ctrl+P** on up to eight processes, then press **Ctrl+Shift+Enter**. The [watchlist](#watching-several-processes) follows those instances once per second while full-list scans are suspended. Starting with `--watch` also skips the initial process inventory. Names and PIDs stay visible as the window narrows. CPU history and handle counts give way to the core readings on smaller displays.

[Eight processes](artifacts/v0.69.0/watchlist.png) · [Narrow window after an exit](artifacts/v0.69.0/watchlist.exit.png) · [Two pins in the light theme](artifacts/v0.69.0/watchlist.pins.png) · [Process list](artifacts/v0.69.0/layout.png)

### Responsiveness on this PC

Four test runs used the unpacked validation kit on Windows 11 build 26100 with 32 logical processors. Each run included 50 warm searches, 50 busy-process launches and 100 trials of each live interaction. Times are in milliseconds. These probes end at Win32 control and paint completion. Desktop composition and display latency are outside the measurements.

| Check | First three p95 values | Final median | Final p95 | Final maximum |
|---|---:|---:|---:|---:|
| Launch through typed search results | 159.9 / 139.0 / 121.9 | 84.0 | 136.6 | 137.9 |
| First positive CPU reading for a busy process | 324.2 / 326.1 / 310.8 | 301.2 | 320.5 | 331.4 |
| Filter live rows | 9.80 / 8.63 / 6.84 | 3.66 | 7.12 | 10.28 |
| Select a live row | 6.94 / 5.47 / 4.96 | 2.33 | 4.64 | 8.47 |
| Reverse PID order | 7.04 / 6.43 / 6.05 | 2.82 | 4.39 | 15.42 |

The [first run](artifacts/v0.69.0/desktop-first.txt) timed out on a later check for a renamed window. The isolated window check passed, including canceling the stale request, closing the selected document and preserving its sibling. The [second](artifacts/v0.69.0/desktop-second.txt) and [third](artifacts/v0.69.0/desktop-third.txt) runs timed out checking F3 wraparound, once with live sorting and once with rows held. The isolated smoke test passed. F3 and the renamed-window check passed in the [fourth run](artifacts/v0.69.0/desktop-fourth.txt). That run stopped waiting for the Recent exits submenu. An [initial retry](artifacts/v0.69.0/tray-first.txt) passed Recent exits and timed out dismissing the tray menu. Both passed together on the next attempt using the same extracted kit. Every check passed across the runs, with no uninterrupted full desktop pass. The exact causes of the timeouts remain uncertain.

A separate test-harness issue involved counting unrelated fixtures by name. The harness now gives each family a unique name and targets the system-monitor child by PID.

### Ten-minute resource use

Five copies ran alongside desktop tests on the same PC. Auto used foreground policy. The lock test sent a session notification to one window and left the desktop unlocked. CPU values show milliseconds of processor time per elapsed second. Memory values show MiB at the end of each run.

| View | CPU ms/s | Private | Working set |
|---|---:|---:|---:|
| Eight watched processes, every second | 2.79 | 2.31 | 14.64 |
| Auto | 4.04 | 4.01 | 16.15 |
| Full table, every second | 16.07 | 4.28 | 16.44 |
| Minimized | 0.00 | 3.88 | 15.59 |
| Simulated lock | 0.00 | 3.87 | 15.64 |

Auto adjusted its scan interval and the watchlist covered eight idle fixtures. Only the full table at a fixed one-second interval tests the original system-wide 1 Hz target. It exceeded 5 ms/s, with 15.18 ms/s spent in kernel time. Both held windows stayed below 0.5 ms/s and excluded a newly launched process until restored. Zero reflects timer precision. The initial collector measurements explain why the full list remains expensive here. With 586 rows, a Windows query alone averaged 9.17 ms of CPU time and parsing reused rows took 0.031 ms. In a separate rotating comparison, a native scan averaged 12.15 ms. The alternative providers were slower or returned fewer complete readings. The watchlist trades system-wide discovery for a fixed set of verified processes.

The watchlist test grew one process's memory, checked that the full list stayed empty, then verified that an exit changed the live count. Separate checks exercised minimum width, hidden pins, restored selection and closing both targets while minimized. The GPU Engine counters returned no samples attributable to the five Pulse processes in a separate 38-second observation. This leaves GPU usage unquantified, including desktop composition.

### Coverage and limits

The release passed 218 standard tests, an accelerated two-hour replay at 300, 1,000 and 5,000 rows, 360 simulated layouts and 1,120 live resize checks. For 4,396 comparisons, CPU and transfer counters stayed between the reference readings and working sets stayed within tolerance. The live one-minute churn check ran 12 cycles with no stale action revival. The longer [two-hour live test](artifacts/v0.68.0/live-churn.txt) used 0.68.

The unsigned executable is 1,008,128 bytes. The entire portable package is 1,013,484 bytes unpacked, below the 3 MiB target. The original [research protocol](research.html#tests) also calls for other machines, controlled load, a cold launch after reboot, sleep, physical lock and display changes, Remote Desktop, Narrator and matched comparisons with other task managers and human testers. Those results remain open.

## Accessibility, fractional scaling and live validation in 0.68

[Portable Windows x64 ZIP](dist/Pulse-0.68.0-win-x64.zip) · [Executable](artifacts/v0.68.0/Pulse.exe) · [Validation kit](dist/Pulse-0.68.0-checks-win-x64.zip) · [Verification log](artifacts/v0.68.0/verification.txt) · [Source archive](artifacts/v0.68.0/source.zip)

The process search, process list, recent exits, refresh selector and executable path now have explicit Windows accessibility names. The search name follows the active page. Windows exposes the complete **Disk & network** label even when the sidebar shows only icons. These changes use [Win32’s native control labeling mechanism](https://learn.microsoft.com/en-us/accessibility-tools-docs/items/win32/edit_name) and add no visible controls or keyboard stops.

At 125% scaling, rounding each tab's position and width separately made Tree overlap Apps by one physical pixel. List, Tree and Apps now use shared edges. A hidden native window exercises 360 layouts at five scales from 100% to 200% and back, in light, dark and high-contrast palettes, across five window sizes with both sidebar and Details states. These tests check child-window geometry with simulated inputs. They leave the system theme and display settings alone.

The process page can reuse one small graphics surface for overview updates. It redraws every affected pixel, releases the surface on layout or display changes, minimization and lock, and falls back to direct drawing if allocation fails. At 32 bits per pixel the retained bitmap is limited to 512 KiB. Performance varies with the graphics driver and desktop load.

### Windows checks

The extracted kit passed 1,120 live resize comparisons, all 13 sidebar destinations, six search contexts, both table names, the refresh selector and the executable path through Microsoft Active Accessibility. It also checked keyboard selection, stale menus, same-name processes, targeted window closure, stalled-window recovery, recent exits, CPU history and tray recovery. The accessibility check reads native names and focusable state. It does not evaluate Narrator speech or navigation order.

All 216 regular Rust tests passed. The normal test command skipped 18 optional tests. Separate runs passed the two-hour synthetic replay, the 360 layout checks and the native collector comparison. Across 6,758 matched process readings the documented CPU and transfer counters fell between the native samples. Working sets stayed within the larger of 5% or 1 MiB tolerance.

The diagnostic build paused its collector for two seconds during startup and again in a separate run with populated rows. On the final kit run, scrolling, filtering, selecting and canceling finished in 60.9 ms during the second stall. A preliminary startup trial missed the two-second typing deadline. Two repeats passed. The diagnostic controls are absent from the portable build.

| Desktop measurement | Trials | Median | p95 |
|---|---:|---:|---:|
| Warm launch to first filtered list, kit run | 50 | 239.7 ms | 432.6 ms |
| Warm launch to positive CPU on the busy fixture | 50 | 310.7 ms | 413.3 ms |
| Filter with live refresh | 100 | 9.93 ms | 19.37 ms |
| Select with live refresh | 100 | 5.69 ms | 14.99 ms |
| Reverse PID order with live refresh | 100 | 6.36 ms | 22.55 ms |

A separate comparison alternated 50 launches of each build. Time to a filtered list was 123.2 ms median and 242.7 ms p95 on 0.68, compared with 124.6 ms and 191.7 ms on 0.67. Both loaded 31 modules. The median changed little and the new build had a slower tail. These timings end at Windows control and paint completion, before display composition. Background load varied. Six rounds of 200 overview repaints favored 0.68 in four rounds, with substantial variation in both versions.

### Ten minutes on the same desktop

The test used Windows 11 Pro build 26100 on a 32-thread Core i9-14900K. Each state had a dedicated instance. The comparison used foreground Auto policy in both versions and a simulated lock notification in one test window. The desktop remained unlocked. Other testing overlapped part of the measurement.

| Mode | CPU time per second | Final private memory | Final working set |
|---|---:|---:|---:|
| 0.68 Auto | 5.81 ms | 5.46 MiB | 7.59 MiB |
| 0.67 Auto | 6.33 ms | 5.24 MiB | 7.70 MiB |
| 0.68 Every 1 s | 24.97 ms | 5.42 MiB | 7.77 MiB |
| 0.68 minimized | 0.00 ms | 4.12 MiB | 2.38 MiB |
| 0.68 simulated lock | 0.08 ms | 4.13 MiB | 3.68 MiB |

Auto consumed about 8% less CPU time than 0.67 Auto in this run and ended with 0.22 MiB more private memory. A single run cannot establish a lasting improvement. Both visible modes exceeded the proposed 5 ms/s budget. The fixed mode spent 23.59 ms/s in kernel time and still collected the full list every second. Both held windows stayed below 0.5 ms/s and excluded a later process until restore or simulated unlock. A zero reading reflects timer precision.

### Two hours of live process churn

The packaged 0.68 build ran for 7,200 seconds with one-second refresh. Every 30 seconds the fixture started a child process, filtered by its PID, selected it and asked it to exit. All 240 cycles passed. After each exit the row, selection and action control disappeared. Clearing the search never revived the selection.

The 25 recorded checkpoints ranged from 4.59 to 5.40 MiB private memory and 163 to 169 handles. Pulse finished at 4.60 MiB private memory, 6.67 MiB working set and 163 handles. CPU time averaged 20.52 ms/s, including 19.06 ms/s in kernel time. The [live log](artifacts/v0.68.0/live-churn.txt) includes the checkpoints. A preliminary run stopped when a child missed the exit timeout. The final harness waits for a readiness acknowledgment and sends an explicit exit command.

The build is unsigned. Remaining validation requires other hardware or Windows versions, a post-reboot launch, sleep and physical lock, actual monitor DPI and high-contrast changes, Remote Desktop, Narrator and a matched usability study with other task managers. The [original targets](research.html#tests) remain reference points. No controlled competitor or deliberately saturated desktop result is claimed here.

## Adaptive refresh and milestone checks in 0.67

[Portable Windows x64 ZIP](dist/Pulse-0.67.0-win-x64.zip) · [Executable](artifacts/v0.67.0/Pulse.exe) · [Layout](artifacts/v0.67.0/layout.png) · [Verification log](artifacts/v0.67.0/verification.txt) · [Source archive](artifacts/v0.67.0/source.zip)

Auto now allows seven seconds between unattended process scans when the median of the last three scans reaches 15 ms. The footer shows the interval. Input, F5 and urgent system changes still trigger faster updates. On a foreground process page, CPU and memory graphs keep their one-second probes. Use **Every 1 s** to catch more short-lived processes. Short labels also use stack storage during painting. Two rounds of repaint measurements were mixed, so there is no clear rendering speedup.

### Results on this desktop

Windows 11 Pro build 26100, Core i9-14900K, 32 logical processors, 31.7 GiB of usable RAM. These are local observations under changing desktop load. The [research plan](research.html#tests) also calls for controlled workloads and different hardware.

| Check | Trials | Median | p95 |
|---|---:|---:|---:|
| Warm launch to visible filtered list after typing `p` | 50 | 116.0 ms | 218.6 ms |
| Warm launch to first positive CPU result for a busy PID | 50 | 335.3 ms | 494.4 ms |
| Filter during live refresh | 100 | 6.21 ms | 18.01 ms |
| Select during live refresh | 100 | 3.98 ms | 9.29 ms |
| Reverse PID sort during live refresh | 100 | 4.64 ms | 10.68 ms |

The live interaction fixture scrolls the table, types a character, selects the first result and reverses the PID order. It checks where the selection lands and waits for Win32 paint completion. The timing excludes desktop composition. The table uses the second interaction run. At p95, the first live run took 15.86 ms to filter, 12.32 ms to select and 11.97 ms to sort. The repeat overlapped a Rust test build. Neither run attempted to hold desktop load constant.

### Ten-minute resource use

Five separate processes ran side by side. Both Auto windows used foreground policy. The lock fixture received a session notification while the physical desktop stayed unlocked.

| Build and mode | CPU time per second | Final private memory | Final working set |
|---|---:|---:|---:|
| 0.67 Auto | 5.47 ms | 4.39 MiB | 17.36 MiB |
| 0.66 Auto | 5.70 ms | 4.42 MiB | 17.37 MiB |
| 0.67 Every 1 s | 18.15 ms | 4.41 MiB | 17.41 MiB |
| 0.67 minimized | 0.00 ms | 3.65 MiB | 15.33 MiB |
| 0.67 simulated lock | 0.00 ms | 3.65 MiB | 15.36 MiB |

Auto used about 70% less CPU time than fixed one-second refresh and 4% less than the previous Auto build in this run. The latter difference needs more trials to establish a trend. Both visible modes exceeded 5 ms/s. The fixed rate spent 17.03 ms/s in kernel time. Private memory stayed well under 25 MiB. Visible instances gained three handles over the run. Both held lists excluded a later process until restore or simulated unlock. Their reported zeros reflect timer precision.

### Correctness and coverage

The reference check compared only matching PIDs and creation times in three consecutive snapshots. Across two ten-round runs, all 9,444 matched Win32 CPU and I/O totals fell inside the surrounding native readings. Three working sets fell outside the larger of 1 MiB or 5% tolerance. Memory can change in either direction between reads. The log includes both comparison runs.

The accelerated replay covers 7,200 simulated seconds at each of 300, 1,000 and 5,000 rows. It replaces 7,057 process instances per size, exercises duplicate names, Persian and Chinese text, unavailable counters and sampling gaps, and checks sorting, filtering, selection, recent exits and CPU history across PID reuse. It uses no external processes and cannot measure Windows resource retention over two hours.

All 216 regular Rust tests passed. Windows checks covered all 13 sidebar pages, 1,120 live resize comparisons, both themes, menu cancellation, a two-second collector stall, stalled-window recovery, sibling window survival, same-name processes, recent exits, CPU history, manual refresh and tray recovery. The unsigned executable is 994,816 bytes. The entire portable package is 999,903 bytes unpacked.

Open validation includes the real two-hour churn run, other hardware and Windows versions, cold launches after reboot, physical lock and sleep, Remote Desktop, Narrator and full scaling and high-contrast coverage. A counterbalanced user study and a matched comparison with other task managers remain outstanding.

## Filtered launch and release checks in 0.66

[Portable Windows x64 ZIP](dist/Pulse-0.66.0-win-x64.zip) · [Executable](artifacts/v0.66.0/Pulse.exe) · [Filtered launch](artifacts/v0.66.0/filter.png) · [Waiting for CPU](artifacts/v0.66.0/cpu.png) · [Verification log](artifacts/v0.66.0/verification.txt) · [Source archive](artifacts/v0.66.0/source.zip)

Launch directly into a search with `Pulse.exe --search "is:hung"`. You can keep typing while Windows gathers process data. Pulse distinguishes an initial scan, a pending CPU reading and a completed search with no results. A held list explains when to use **F5**. The unsigned executable is 971 KiB and the ZIP is 499,398 bytes. File properties in Explorer identify the version. The startup diagnostics build is labeled separately and excluded from the package.

### Launch measurements

The following measurements used 20 alternating warm launches per build on the same busy workstation. Times are milliseconds. The first two rows start at the launch request. The last row isolates the first search after the list is ready.

| Check | 0.65 median / p95 | 0.66 median / p95 |
|---|---:|---:|
| First nonempty process list | 525.2 / 1338.2 | 527.9 / 1092.7 |
| Filtered list after typing p | 549.9 / 1358.5 | 542.3 / 1122.0 |
| First search after list ready | 18.8 / 24.0 | 18.9 / 51.3 |

The median startup times were close. The first search had a slower tail in 0.66. Both builds missed the proposed 500 ms loaded launch target. The test checks the edit and list controls and pending repaints. It does not time the frame reaching the display. This desktop had roughly 900 processes during the final checks, above the 300–600 suggested in [the research plan](research.html#tests).

A separate 20-launch run filtered to a busy test PID with positive CPU. The first valid matching row took 714.9 ms at the median and 1235.6 ms at p95, within the proposed 1500 ms loaded target. The diagnostic build accepted a replacement filter during a two-second collector delay and applied it when the first snapshot arrived. Closing a separate delayed instance took 453 ms from launch. A zero-result test verified that the waiting message repainted even when the row count stayed at zero.

### Ten-minute resource check

Four separate Pulse windows ran concurrently on the same desktop. Auto used foreground policy. The lock test sent a session notification to one window. Each held list excluded the later-launched Auto process until restore or simulated unlock. An initial run lost its expected window state and was excluded. All ten one-minute checkpoints passed on the repeat.

| Mode | CPU time per second | Private memory at end | Working set at end |
|---|---:|---:|---:|
| Auto | 6.41 ms | 4.76 MiB | 8.95 MiB |
| Every 1 s | 21.25 ms | 4.81 MiB | 7.07 MiB |
| Minimized | 0.00 ms | 4.16 MiB | 1.84 MiB |
| Simulated lock | 0.00 ms | 4.21 MiB | 1.84 MiB |

Auto consumed about 70% less CPU time than fixed one-second refresh. Both modes exceeded 5 ms/s. The fixed mode spent 19.95 ms/s in kernel time. The two held windows stayed below the 0.5 ms/s budget. Their displayed zeros reflect timer precision. All four ended below 5 MiB of private memory. Each visible process window gained three handles over the run.

### Verification scope

All 215 regular Rust tests passed. The standard run skipped 15 optional fixtures and benchmarks. Formatting and Clippy passed. Windows checks passed for all 13 sidebar pages, 22 startup controls, six columns, 1,120 live resize comparisons, both themes, menus, typing, filtering, selection, process details and restoring the live list. The search paint check now compares a stable snapshot so normal process churn cannot change the count between captures. Live row changes have separate coverage. Menu checks wait for the native menu loop to finish dismissing.

The earlier functional pass also covered stalled-window recovery, targeted window closure on a fixture, process identity, memory, CPU charts, disk and network, manual refresh and sampling across pages. The log identifies the earlier build and the final package separately. The executable code sections matched after adding the Windows version resource.

The results apply to this workstation. Human usability studies, other hardware, a physical lock or sleep cycle, post-reboot timings, Remote Desktop and the two-hour churn protocol were outside this run. The build remains local and unsigned.

## Disk active time in 0.65

[Windows x64 build](artifacts/v0.65.0/Pulse.exe) · [All disks](artifacts/v0.65.0/page-activity.png) · [Single drive comparison](artifacts/v0.65.0/page-drive.png) · [Minimum size](artifacts/v0.65.0/small-activity.png) · [Verification log](artifacts/v0.65.0/verification.txt) · [Source archive](artifacts/v0.65.0/source.zip)

Press **D**, then **T** in **Disk and network**. The first line follows the busiest disk. The second shows the average across drives. In the live test, one disk was 100% active while the other was idle, giving a 50% average. **1** jumps to a peak and the footer identifies the drive at that time. Choose that drive and switch to response time or IOPS to investigate the same interval. Single-disk systems use one line.

The existing one-second query reads one additional counter per disk while this page is open. The unsigned executable grew by 3.5 KiB to 969 KiB.

| Same-session measurement | 0.64 | 0.65 |
|---|---:|---:|
| Disk and network, private memory | 6.98 MiB | 7.57 MiB |
| Disk and network, CPU time per second | 3.62 ms | 4.16 ms |
| Disk and network, worker cycles per second | 4.87 million | 4.76 million |
| Median forced redraw, 80 frames | 6.697 million cycles | 6.606 million cycles |
| First nonempty list, median of 12 warm launches | 838.4 ms | 638.1 ms |
| Slowest of 12 warm launches | 1364.7 ms | 4750.2 ms |
| Median first search after list ready | 24.9 ms | 23.5 ms |

The paired 30-second test ran both builds in the default bytes view. Private memory rose 0.59 MiB and CPU time rose 0.54 ms per second. A separate ten-second run of 0.65 used 6.84 MiB. Short CPU measurements are coarse.

The PC was under heavy disk load during testing. The identical 0.64 executable had a 103.8 ms median during its release check. Both builds were slower this time, and 0.65 had a 4.75-second outlier. The sample is too small to establish a startup improvement or isolate the cause of the outlier. In a separate process-list check, both builds loaded 31 modules and left the performance counter library unloaded.

All 213 regular Rust tests passed. The standard run skipped 15 optional tests and fixtures. A separate live run verified both physical disks against the raw timers. Synthetic tests cover a single drive, hot-plug changes, resets, idle-time overshoot and pinned samples. Windows checks covered all 13 sidebar pages, F5, keyboard and context menus, both themes and 1,120 live resize comparisons. Two preliminary smoke runs stopped on a pixel difference in the search count badge and a timeout opening the More menu, respectively. The full smoke suite passed on the next run with the same executable, checks and timeouts. The cause of the intermittent failures remains unconfirmed.

## Disk response time in 0.64

[Windows x64 build](artifacts/v0.64.0/Pulse.exe) · [Response time](artifacts/v0.64.0/page-response.png) · [Disk menu](artifacts/v0.64.0/disk-menu.png) · [Minimum size](artifacts/v0.64.0/small-response.png) · [Verification log](artifacts/v0.64.0/verification.txt) · [Source archive](artifacts/v0.64.0/source.zip)

Pin a spike in **Disk and network**, then press **D** and **R**. Read and write timings share the same history as throughput and IOPS. Use **1** or **2** to jump to the highest read or write average. Switch disks to compare them at that instant.

The existing one-second worker collects two more counters only while this page is active. The unsigned executable grew by 3.5 KiB to 965.5 KiB. In a separate process-list check, both builds loaded 33 modules and left the performance counter library unloaded.

| Measurement on this PC | 0.63 | 0.64 |
|---|---:|---:|
| First nonempty list, median of 40 warm launches | 112.8 ms | 103.8 ms |
| First nonempty list, 95th percentile | 279.3 ms | 233.4 ms |
| First search after list ready, median | 17.6 ms | 14.2 ms |
| Disk and network, private memory | 7.51 MiB | 7.01 MiB |
| Disk and network, CPU time per second | 3.64 ms | 2.08 ms |
| Disk and network, worker cycles per second | 3.70 million | 4.13 million |
| Median forced redraw, 80 frames | 3.905 million cycles | 3.736 million cycles |

The chart comparison ran both versions together for 30 seconds in the default bytes view. Worker cycles rose about 12%. The short CPU measurements are coarse, and launch times varied widely. These results do not establish a speedup.

All 209 regular Rust tests passed. The standard run skipped 15 optional tests and fixtures. A separate live run read two disks, and recalculating the four read and write averages from the raw counters matched Pulse. Windows checks covered both themes, all 13 sidebar pages, the disk and adapter menus, metric changes with a pinned sample, F5 and 1,120 live resize comparisons. Three initial UI runs timed out opening a menu or Details. All three passed on rerun with the same executable and time limits.

## Faster initial window layout in 0.63

[Windows x64 build](artifacts/v0.63.0/Pulse.exe) · [Layout check](artifacts/v0.63.0/layout.png) · [Verification log](artifacts/v0.63.0/verification.txt) · [Source archive](artifacts/v0.63.0/source.zip)

Pulse now uses the same layout calculation at launch and on resize. It creates native controls at their intended positions and inserts the process columns at their calculated widths. It batches table changes until the header, fonts, row height and theme are ready. The refresh selector gets a final sizing pass after its font is set. This corrected a one-pixel difference found by the new layout check.

### Where launch time went

The initial trace showed the first process scan finishing while Windows was still creating controls. To measure layout separately, I built the 0.62 startup path and the revised version with matching timing checkpoints. The launcher alternated them for 24 launches each. These figures are medians in milliseconds. Each interval is measured within a launch. The worker runs in parallel, so the scan time overlaps the other rows.

| Stage | 0.62 | 0.63 |
| --- | ---: | ---: |
| Launch request to entry into Pulse | 27.57 | 27.70 |
| First process scan | 9.53 | 9.30 |
| Main window created to layout complete | 45.55 | 38.08 |
| Layout complete to populated table paint | 28.12 | 27.57 |
| Launch request to populated table paint | 112.02 | 108.34 |

Median time spent setting up the window after creation fell by 16%. The 95th percentile for the full launch to first populated paint rose from 166.01 to 233.88 ms. Time before entering Pulse also varied, with a 95th percentile of 46.03 ms for 0.62 and 105.35 ms for 0.63. Tracing is compiled out of the portable build.

### Portable build comparison

Each completed round alternated 40 warm launches per build. The test queries the first populated process list, filters it, selects Pulse by PID and verifies the path in Details. Times below are milliseconds from the launch request to the first nonempty list response.

| Launch order at start of round | 0.62 median / p95 | 0.63 median / p95 |
| --- | ---: | ---: |
| Distribution build first | 106.5 / 134.3 | 103.1 / 152.1 |
| Previous version first, both archived builds | 79.4 / 112.2 | 76.1 / 111.4 |

The process list responded about 3 ms sooner at the median in both comparisons. The 95th percentile changed direction between rounds. Both versions ran much faster than during the 0.62 release measurements, including the identical archived 0.62 binary. The earlier slowdown remains unexplained. Two preliminary reverse-order attempts timed out during the first-use checks and are excluded. Added diagnostics identified the second timeout while opening Details in 0.62. The next run passed without changing the timing limit or readiness checks.

The new unsigned executable is 962 KiB, up 0.5 KiB. Both builds loaded 33 modules on this desktop. The release passed 206 regular tests, a startup geometry check at 96 DPI, 1,120 live resize checks, all 13 sidebar pages, column changes, list repaint tests and standalone monitor checks.

## Physical disk activity in 0.62

[Windows x64 build](artifacts/v0.62.0/Pulse.exe) · [Disk picker](artifacts/v0.62.0/disk-menu.png) · [IOPS and Ethernet](artifacts/v0.62.0/page-disk.png) · [Second disk](artifacts/v0.62.0/second-disk.png) · [Minimum size](artifacts/v0.62.0/small.png) · [Verification log](artifacts/v0.62.0/verification.txt) · [Source archive](artifacts/v0.62.0/source.zip)

Press **Ctrl+Shift+M**, then **D**. Choose a disk, mark a burst and switch to **Operations per second**. The disk readings, peaks and observed counts update for that selection. Press **A** to inspect a network adapter at the same time. See [Disk and network](#disk-and-network) for details.

Pulse adds four per-instance counters to the same one-second disk query. It reuses one buffer for the Windows counter arrays and keeps up to a minute of samples per device. The default combined byte view still uses the Windows total when available. If individual counters disappear, Pulse leaves a gap in that device’s graph.

The unsigned executable grew by 7.5 KiB to 961.5 KiB. The build passed 206 regular tests and a separate live counter test. The Windows fixture switched between two physical disks and one Ethernet adapter. It exercised the device menus, keyboard shortcuts, rates, F5, compact mode and the full page. Synthetic tests covered missing operation counters, counter resets and changes to the set of connected disks.

### Measurements on this PC

Both standalone monitors ran together for 30 seconds in the default combined byte view. Neither populated the process table. A separate redraw test alternated which build painted first across 80 measured frames per window.

| Disk and network | 0.61 | 0.62 |
| --- | ---: | ---: |
| CPU time, ms per second | 3.63 | 2.60 |
| Private memory, MiB | 6.87 | 7.22 |
| Median redraw, million UI thread cycles | 3.858 | 3.786 |
| 95th percentile redraw, million UI thread cycles | 5.571 | 5.621 |

Private memory rose by 0.35 MiB in this comparison. Redraw costs were close. The CPU timing is too coarse to establish a speedup. A separate ten-second run of 0.62 measured 6.24 ms/s and 6.83 MiB.

The first startup test stopped at the Details path check. The test now waits for the exact executable path within the timed interval and verifies it again after painting. Both builds completed the two comparisons below. Each row gives the median and 95th percentile time to the first populated process list.

| Warm launches per build | 0.61 median / p95, ms | 0.62 median / p95, ms |
| --- | ---: | ---: |
| 40, distribution build first | 424.3 / 1064.9 | 480.9 / 1280.2 |
| 24, both version folders, previous build first | 350.1 / 1673.6 | 518.6 / 889.1 |

Median startup was slower in both runs. The 95th percentile varied in both directions. Both versions loaded 31 modules during normal startup. The physical disk counters open only in Disk and network. The reason for the slower startup remains unresolved.

## Network adapter history in 0.61

[Windows x64 build](artifacts/v0.61.0/Pulse.exe) · [Adapter picker](artifacts/v0.61.0/adapter-menu.png) · [Ethernet history](artifacts/v0.61.0/page-adapter.png) · [Minimum size](artifacts/v0.61.0/small.png) · [Verification log](artifacts/v0.61.0/verification.txt) · [Source archive](artifacts/v0.61.0/source.zip)

Press **Ctrl+Shift+M**, mark a moment on the network graph and press **A**. Pick a hardware adapter to check its contribution at that time. The same menu lets you choose decimal bits per second. See [Disk and network](#disk-and-network) for link speeds, gaps and observed totals.

Pulse reuses the adapter rows returned by its existing one-second network query. Each active adapter has at most 64 readings spanning up to one minute. Switching adapters changes the displayed series without restarting collection. Each chart now draws ten grid lines in one Windows graphics call.

The unsigned executable is 954 KiB, up 9 KiB. The build passed 203 regular tests, a separate live counter test, all 13 sidebar pages and 1,120 live resize checks. The PC had one active Ethernet adapter. Synthetic tests covered multiple adapters, renaming, disconnection, reconnects and history rollover.

### Measurements on this PC

Two standalone Disk and network monitors ran together for 30 seconds. Both kept the process table empty. A separate test then alternated 80 forced redraws per window.

| Disk and network | 0.60 | 0.61 |
| --- | ---: | ---: |
| CPU time, ms per second | 4.16 | 2.08 |
| Private memory, MiB | 7.31 | 6.88 |
| Median redraw, million UI thread cycles | 3.602 | 3.650 |
| 95th percentile redraw, million UI thread cycles | 4.202 | 4.365 |

Median redraw cost rose by about 1.3%. The CPU comparison covers a short interval with coarse Windows accounting. A separate ten-second run of 0.61 measured 3.12 ms/s and 7.22 MiB of private memory.

Time to the first populated process list varied across three comparisons. Each alternated 40 warm launches per build. All runs used the archived 0.60 executable. The last run also launched 0.61 from its version folder. That file matched the distribution executable byte for byte.

| Launch comparison | 0.60 median / p95, ms | 0.61 median / p95, ms |
| --- | ---: | ---: |
| Distribution build first | 107.0 / 290.1 | 117.0 / 417.4 |
| Previous build first | 116.2 / 251.7 | 131.3 / 458.0 |
| Both version folders | 97.0 / 448.1 | 91.0 / 225.4 |

The distribution build started more slowly in both comparisons. The third comparison reversed the result. Both builds loaded 31 modules. These runs do not establish the cause of the variation.

## Inspect disk and network activity together in 0.60

[Windows x64 build](artifacts/v0.60.0/Pulse.exe) · [Linked charts](artifacts/v0.60.0/page-marker.png) · [Live view](artifacts/v0.60.0/page.png) · [Compact monitor](artifacts/v0.60.0/marker.png) · [Minimum size](artifacts/v0.60.0/small-marker.png) · [Verification log](artifacts/v0.60.0/verification.txt) · [Source archive](artifacts/v0.60.0/source.zip)

Press **Ctrl+Shift+M**, then **4** to find the biggest outgoing burst on the chart. The disk readings show what the machine was reading and writing during that same interval. These are machine-wide measurements. Timing alone cannot identify the process responsible. See [Disk and network](#disk-and-network) for peak shortcuts, observed byte totals and how Pulse handles gaps.

The charts use the existing one-second counters and bounded history. A refresh now discards any outstanding reading from before the reset. The executable grew by 6.5 KiB to 945 KiB. It remains unsigned.

### Measurements on this PC

Both standalone monitors ran together for 25 seconds with an empty process table. A separate repaint test alternated which window drew first over 80 measured frames per build.

| Disk and network | 0.59 | 0.60 |
| --- | ---: | ---: |
| CPU time, ms per second | 1.87 | 1.25 |
| Private memory, MiB | 6.88 | 7.09 |
| Median redraw, million UI thread cycles | 4.107 | 4.369 |
| 95th percentile redraw, million UI thread cycles | 6.170 | 6.098 |

The additional chart controls increased median redraw cost by about 6%. The CPU time difference amounts to one Windows accounting tick over the run. It is too small to establish a speedup.

Across 40 alternating warm launches per build, the median time to the first populated process list was 166.6 ms in 0.60 and 176.1 ms in 0.59. The 95th percentiles were 368.6 and 435.5 ms. Opening Details for the first time had a higher 95th percentile in 0.60 at 209.6 ms versus 128.6 ms. Both builds loaded 31 modules. Launch times varied substantially.

The build passed 198 regular tests. A separate live counter test read both sources. Windows checks covered chart inspection, live updates, both themes, all 13 sidebar pages, 1,120 live resize checks, menus and process list repainting.

## Expanded CPU charts and faster grid drawing in 0.59

[Windows x64 build](artifacts/v0.59.0/Pulse.exe) · [Expanded chart](artifacts/v0.59.0/detail.png) · [Marked sample](artifacts/v0.59.0/marker.png) · [Same time on another core](artifacts/v0.59.0/detail-next.png) · [Minimum size](artifacts/v0.59.0/marker-small.png) · [Verification log](artifacts/v0.59.0/verification.txt) · [Source archive](artifacts/v0.59.0/source.zip)

Press **Ctrl+G**, double-click a chart and click a point on the plot. **Next** shows what another CPU was doing at the same time. Choose **Live** to follow new readings or **All charts** to restore the grid. See [Inspecting one CPU or core](#inspecting-one-cpu-or-core) for keyboard controls and how Pulse calculates the average and peak.

The grid now calculates both traces in one pass through each tile’s samples, groups fills and lines by color, and draws numeric labels with one font per column. Gaps still separate samples. Logical and physical modes continue to share the same one-second readings. The expanded chart runs from this history without another Windows query.

### Measurements on this PC

The comparison opened 0.58 and 0.59 together in standalone mode with kernel time enabled. Both windows kept the process table empty. The live test measured 20 seconds per mode. The separate redraw test alternated which build painted first and recorded UI thread cycles over 80 forced frames per window and mode.

| Processor view | Live CPU, 0.58 → 0.59 (ms/s) | Median redraw, 0.58 → 0.59 (million UI cycles) |
| --- | ---: | ---: |
| 32 logical CPUs | 3.90 → 2.34 | 12.491 → 5.947 |
| 24 physical cores | 9.37 → 3.12 | 10.492 → 9.479 |

Private memory in the paired chart comparison was 2.31–2.32 MiB. A separate six-second run of 0.59 measured 5.20 ms/s for both modes. The 5 ms/s target remains open. Workload, clock frequency, history length and CPU accounting granularity affect these numbers.

Across 40 alternating warm launches per build, the first populated list took a median 102.3 ms in 0.59 versus 108.4 ms in 0.58. The 95th percentiles were 198.9 and 183.9 ms, respectively. The 95th percentile for first opening Details also rose from 41.6 to 118.9 ms. These measurements do not show a consistent startup improvement. Both builds loaded 31 modules. The new unsigned executable is 938.5 KiB, up 13 KiB.

All 196 regular Rust tests passed, with 15 optional tests and fixtures skipped. The Windows checks covered marker selection and release, chart navigation, both themes, minimum size, kernel traces, switching chart modes, 13 sidebar pages, and 1,120 live resize comparisons. The marker expiry test advances synthetic timestamps past the 60-second history limit.

## Physical core charts in 0.58

[Windows x64 build](artifacts/v0.58.0/Pulse.exe) · [Logical CPUs](artifacts/v0.58.0/logical.png) · [Physical cores](artifacts/v0.58.0/core.png) · [Minimum size](artifacts/v0.58.0/core-small.png) · [Overview](artifacts/v0.58.0/overview.png) · [Verification log](artifacts/v0.58.0/verification.txt) · [Source archive](artifacts/v0.58.0/source.zip)

Press **Ctrl+G** and choose **Cores** to see how work is distributed across physical cores. The switch reuses the same one-second samples. Click a chart to see its hardware threads, or press **Space** to compare the two views. The overview and grid now show uptime, and wider grids show the CPU model and socket count when available. See [Logical processors](#logical-processors) for how Pulse calculates each reading.

Windows reported 32 logical processors on 24 physical cores on this PC. Eight cores had two hardware threads each and 16 had one each. In the compact view, [core 0](artifacts/v0.58.0/core-small.png) maps to CPUs 0 and 1 while [core 23](artifacts/v0.58.0/core-last.png) maps to CPU 31. The tests also cover nonconsecutive sibling IDs and reject incomplete or overlapping maps.

### Measurements on this PC

With kernel times enabled, the standalone charts used 2.31 MiB of private memory in both modes. Over consecutive 12-second intervals, the logical CPU grid used 6.50 ms of CPU time per second and the physical core grid used 5.20 ms/s. The process table stayed empty. The grids had different tile counts and amounts of history during these measurements. Both readings exceeded the 5 ms/s target. The unsigned executable grew by 13 KiB to 925.5 KiB.

The paired Auto tests ran with the processor grid closed and sent Home every seven seconds. With 576 visible rows, 0.58 used 7.44 ms/s and 0.57 used 10.40 ms/s. With 559 rows and the launch order reversed, 0.58 used 7.44 ms/s versus 5.95 ms/s. The results varied by run. Both versions loaded 31 modules in the startup check, with no optional libraries detected. Private memory at that checkpoint was 3.97 MiB for 0.58 and 4.03 MiB for 0.57.

The first populated list took a median 211.5 ms in 0.58 versus 175.2 ms in 0.57 over 40 alternating warm launches per build. The 95th percentiles were 366.1 and 477.3 ms, respectively. Both builds had outliers over 1.4 seconds. In a second run measuring only startup, 24 launches per build yielded medians of 105.1 and 102.5 ms and 95th percentiles of 192.8 and 628.3 ms. Both comparisons had a slower median for 0.58. The size of that difference varied considerably with system load.

All 191 regular Rust tests passed. The standard run skipped 15 optional tests and fixtures. Windows checks passed for grouped charts, keyboard and mouse controls, changing themes, restoring from minimize, overview, Memory, disk and network, all 13 sidebar pages, and 1,120 live resize comparisons. The resize script used its default test location because the pointer position was unavailable.

## Memory usage in 0.57

[Windows x64 build](artifacts/v0.57.0/Pulse.exe) · [Performance page](artifacts/v0.57.0/page.png) · [Compact dark](artifacts/v0.57.0/direct.png) · [Minimum size, light](artifacts/v0.57.0/small.png) · [Verification log](artifacts/v0.57.0/verification.txt) · [Source archive](artifacts/v0.57.0/source.zip)

Use **Ctrl+Shift+U** to check how much RAM is available and how close Windows is to its commit limit. The readouts below the totals show how many bytes each value has gained or lost. The comparison uses the latest continuous samples and keeps each reading’s original limit. See [Memory usage](#memory-usage) for the controls and counter definitions.

### Measurements on this PC

In a 15-second run of `Pulse.exe --memory`, the packaged monitor used 4.17 ms of CPU time per second and 3.09 MiB of private memory. The initial one-second version used 7.29 ms/s and 3.17 MiB in an earlier run. The two-second version trades time resolution for lower query frequency. F5 changed the rendered graph in 47 ms in the test. The standalone tests kept the process table empty throughout. Opening Memory inside the main window also keeps the existing five-second background process scan.

The new counter request runs only on the Memory page. History stays in memory for up to a minute and has a hard limit of 64 points, including manual refreshes. The executable is unsigned and grew by 11 KiB to 912.5 KiB.

Across 40 alternating warm launches of each version, the median time to a populated list was 67.8 ms in 0.57 and 67.9 ms in 0.56. The 95th percentiles were 73.2 and 73.7 ms. The startup check measured 3.64 MiB of private memory in 0.57 and 3.63 MiB in 0.56. Both loaded 33 modules. These checks time control responses on this machine and exclude presentation latency.

The following runs used the unfiltered process list in foreground Auto with Memory closed. The test sent Home to each search field every seven seconds, then reversed launch order in the second round. Values are milliseconds of CPU time per second.

| Duration per round | 0.56, rounds 1 and 2 | 0.57, rounds 1 and 2 |
| --- | ---: | ---: |
| 21 s | 2.97 / 2.97 | 3.72 / 5.95 |
| 35 s | 5.80 / 6.69 | 5.80 / 4.46 |

The shorter runs favored 0.56. The longer runs were tied or favored 0.57. The system workload varied and CPU accounting is coarse at these durations. There was no consistent change in process-list cost and the 5 ms/s target remains open. In a separate 12-second run without input, Auto used 2.60 ms/s and fixed one-second refresh used 9.10 ms/s.

All 185 regular Rust tests passed, including a live check of total physical memory. The standard test run skipped 15 optional tests and fixtures. Windows checks covered light and dark themes, the Memory chart, compact launch, minimize and restore, switching monitors, returning to a filtered selection, all 13 sidebar pages and 1,120 live resize comparisons.

## Top processes and Auto refresh in 0.56

[Windows x64 build](artifacts/v0.56.0/Pulse.exe) · [CPU menu](artifacts/v0.56.0/cpu.png) · [Memory menu](artifacts/v0.56.0/memory.png) · [Expired snapshot](artifacts/v0.56.0/stale.png) · [Verification log](artifacts/v0.56.0/verification.txt) · [Source archive](artifacts/v0.56.0/source.zip)

Right-click either overview card or press **Ctrl+Shift+I** on the process list. **Top processes** ranks up to five entries from the latest full scan, including processes hidden by a search or grouping. The timestamp tells you which scan supplied the numbers. The CPU ranking needs two readings and excludes idle processes. The memory ranking uses each process’s working set, which can include shared pages.

The menu calculates the ranking only when opened or switched. It keeps the original PID and creation time for each choice so an update cannot redirect it to a new process in the same position. If the latest scan has lost that process or the snapshot has expired, Pulse leaves your view in place. Choose **Refresh now** on an expired snapshot to take another reading without leaving Manual mode.

### Measurements on this PC

In a 428-row test of 0.55, querying Windows used 4.792 ms of CPU time per scan and parsing reused rows used 0.016 ms. This made reducing redundant queries the priority. The shorter fast period after an isolated input lets Auto return to slower scans sooner on machines with costly queries. Choose **Every 1 s** when looking for brief processes.

Replaying [91 recorded system readings](artifacts/v0.56.0/load.txt) with a key every seven seconds resulted in the following full scan counts. This simulation varies scan duration while keeping input and load identical.

| Simulated scan time | 0.55 policy | 0.56 policy |
| --- | ---: | ---: |
| 4 ms | 91 | 91 |
| 5 ms | 89 | 41 |
| 10 ms | 88 | 40 |

The unsigned build is 901.5 KiB, up 5 KiB. In 40 alternating warm launches per build, the first populated list was ready in a median 67.5 ms (95th percentile 77.9 ms) versus 68.1 ms (79.4 ms) in 0.55. The startup check measured 3.66 MiB of private memory in 0.56 and 3.69 MiB in 0.55. Both loaded 33 modules. All 178 regular Rust tests passed, with 15 optional tests and fixtures skipped. The Windows checks passed in both themes, across 13 sidebar pages and in 1,120 live resize comparisons.

The paired live tests below requested foreground Auto for both windows and reversed launch order in the second round. Values are milliseconds of CPU time per second.

| Workload | 0.55, rounds 1 and 2 | 0.56, rounds 1 and 2 |
| --- | ---: | ---: |
| Home every seven seconds, unfiltered List, 21 seconds | 6.69 / 8.17 | 5.95 / 3.72 |
| Company search with Details, 20 seconds | 2.34 / 3.12 | 4.69 / 0.78 |

Both input runs improved. The filtered results varied in direction and the 5 ms/s goal remains open. In a separate 12-second run without input, Auto measured 1.30 ms/s versus 9.10 ms/s for fixed one-second refresh. A keypress returned the footer to the fast interval in 26 ms. This measures the indicator change, not the next completed scan. Windows CPU accounting is coarse over short intervals and the system workload varied.

## Notification area meter in 0.55

[Windows x64 build](artifacts/v0.55.0/Pulse.exe) · [Options](artifacts/v0.55.0/options.png) · [Tray menu](artifacts/v0.55.0/tray.png) · [Verification log](artifacts/v0.55.0/verification.txt) · [Source archive](artifacts/v0.55.0/source.zip)

The portable unsigned build is 896.5 KiB, up 4.5 KiB from 0.54. The tray option uses the existing UI thread with a timer only while the meter is active. Pulse reuses the native icon until a bar changes height or becomes unavailable. Ordinary minimize keeps the taskbar button and leaves sampling asleep.

The tray test registers an actual notification icon, checks that Windows can locate it, removes just the test instance's entry and verifies automatic recovery. It simulates mouse, keyboard and session callbacks on the test window. It checks selection and maximized placement after restore, menu dismissal, opt-out, exit and removal of the icon. It leaves Explorer running and Windows unlocked. A separate native drawing test checks both bar colors, fill levels and transparent corners.

On December 23, 2026, formatting, Clippy and 174 active Rust tests passed. Fifteen optional tests were skipped. Desktop checks covered the two themes, menu navigation, all 13 sidebar pages, and 1,120 live resize comparisons.

In 40 alternating warm launches per build, the median time to the first populated list was 69.3 ms for 0.55 and 69.5 ms for 0.54. The 95th percentiles were 100.5 and 96.0 ms. Both builds loaded 33 modules, with none of the optional libraries detected by the startup script. The meter uses [Shell_NotifyIconW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw) with version 4 callbacks and [Shell_NotifyIconGetRect](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyicongetrect) for menu placement.

During a 24-second tray run, the packaged build used 4.12 MiB of private memory. The UI thread averaged 0.36 million cycles per second and the worker threads averaged 0.00 million at the test's precision. CPU time rounded to 0.00 ms/s despite measurable UI work. GDI object counts went from 66 to 64 and USER object counts from 62 to 61. This short run did not show a buildup of handles.

With the tray feature off, two paired 20-second Auto tests with company search and Details open measured 7.81 and 4.69 ms/s of CPU time in 0.55 versus 5.46 and 4.68 in 0.54. The 35-second pairs measured 4.91 and 2.68 ms/s versus 6.69 and 3.57. The results varied across runs. They do not establish an overall Auto speedup, and the 5 ms/s target remains open.

## Pause list in 0.54

[Windows x64 build](artifacts/v0.54.0/Pulse.exe) · [Paused view](artifacts/v0.54.0/paused.png) · [After F5](artifacts/v0.54.0/refreshed.png) · [Verification log](artifacts/v0.54.0/verification.txt) · [Source archive](artifacts/v0.54.0/source.zip)

The **Pause** key and **Pause list** refresh option hold the process rows while the two overview graphs continue updating. The sampling worker reads system counters once a second and keeps up to a minute of graph points between refreshes. Graph samples leave the process timestamp, CPU and I/O baselines, and action eligibility unchanged. Auto now evaluates the outgoing snapshot against its previous refresh deadline. Switching from five seconds to one second can update just the timing label without forcing a full repaint.

The unsigned Windows x64 executable is 892 KiB, up 1 KiB. On December 23, 2026, formatting, Clippy and 172 active Rust tests passed. Fifteen optional tests were skipped. Desktop checks covered both themes, all 13 sidebar pages, 1,120 live resize comparisons, Pause key repeats, F5, stale actions, view changes and recovery from minimize. The held table kept a process that had exited until an explicit refresh. The tests used a disposable process for this check.

Over 40 alternating warm launches per build, the median time to the first populated list was 88.6 ms for 0.54 and 87.3 ms for 0.53. The 95th percentiles were 156.4 and 156.7 ms respectively. Both builds loaded 33 modules with no optional libraries detected. In a separate collector test on 0.53 with 422 rows, a Windows process query took 5.312 ms of CPU time per scan and parsing reused rows took 0.023 ms.

### Live cost of holding the process list

Two paired 20-second runs of 0.54 used the same company search and the same executable selected in Details. The windows swapped launch order in the second run. Each row below shows both measurements.

| Measurement | Pause list | Auto |
| --- | ---: | ---: |
| Worker threads, million cycles per second | 0.32 / 0.31 | 7.94 / 7.96 |
| UI thread, million cycles per second | 3.03 / 2.70 | 4.18 / 3.87 |
| CPU time, ms per second | 1.56 / 0.00 | 3.90 / 3.90 |
| Private memory, MiB | 4.05 / 3.99 | 4.05 / 3.99 |

Holding the rows reduced worker cycles by about 96% on this desktop. The graphs continued to update. Windows reported zero CPU time in one short sample despite measurable CPU cycles, so the timing figures are approximate.

In a separate comparison with Auto active in both versions, 0.54 used 3.90 and 2.34 ms/s of CPU time. The 0.53 runs used 3.90 and 3.12 ms/s. All four were below the 5 ms/s target on this workload. The small differences and mixed cycle counts do not establish a general Auto speedup.

## Smaller executable and filtered views in 0.53

[Windows x64 build](artifacts/v0.53.0/Pulse.exe) · [Verification log](artifacts/v0.53.0/verification.txt) · [Source archive](artifacts/v0.53.0/source.zip)

The portable executable is 891 KiB, down from 1,021.5 KiB in 0.52. The release build uses Rust's `opt-level = "z"` and retains link-time optimization. There are no new runtime dependencies.

Company, description and path searches remember the first process that still needs a lookup. A refresh checks every row again while matching the filter, so a new process or a reused PID can appear anywhere in the snapshot. Interrupted batches retry unanswered requests. Pulse updates the search status and the affected Details cards independently. A change to Age no longer redraws the process icon, file information and four other cards.

The local checks on December 23, 2026 passed formatting, Clippy, 171 Rust tests, all 13 sidebar pages, both themes and 1,120 live resize comparisons. Fifteen optional tests were skipped in the normal test run. The file search test observed Age advancing and compared live pixels in all five cards with a full repaint at two window sizes.

### Live Windows measurements

The packaged builds reached a populated list in a median 70.8 ms for 0.53 and 70.9 ms for 0.52 across 60 alternating warm launches apiece. Slow launches were worse in 0.53. The 95th percentiles were 152.4 and 99.6 ms respectively. The earlier 40-launch run also favored 0.52 at the 95th percentile, 149.2 versus 118.7 ms. Median time from opening Details to a verified path was 13.1 ms for 0.53 and 12.6 ms for 0.52 in the 60-launch run. Both loaded 33 modules, with no optional libraries detected at startup.

A third comparison stopped each process after the first populated list, without performing the search and Details steps between launches. Over 80 launches per build, the medians were 59.0 and 59.5 ms, and the 95th percentiles were 74.5 and 78.7 ms for 0.53 and 0.52 respectively. The earlier difference in slow launches did not recur in this run.

Two paired 25-second Auto runs with `company:Microsoft Corporation` and Details open measured 3.75 and 5.62 ms of CPU time per second for 0.53, compared with 6.25 in both runs for 0.52. Private memory was 4.00–4.09 MiB for 0.53. A separate 20-second test of the packaged build recorded 5.47 ms/s. The 5 ms/s target remains open. UI thread cycles were close between builds, and short CPU measurements varied with background activity.

### File search benchmark

The release benchmark simulates a search with no matching files. The first pass includes preparing 32-process batches and accepting empty results with allocated capacity reused. A cached refresh rebuilds the view with all answers available. Both exclude file I/O, worker messages and drawing. Times are medians in microseconds.

| Processes | First pass 0.52 | First pass 0.53 | Cached 0.52 | Cached 0.53 |
| ---: | ---: | ---: | ---: | ---: |
| 500 | 53.05 | 36.73 | 10.41 | 12.95 |
| 1,000 | 173.08 | 73.30 | 21.32 | 26.59 |
| 5,000 | 4,099.73 | 377.00 | 123.44 | 135.44 |

The first pass improved most on large lists. Cached refreshes took an extra 2.54–12.00 µs in this test. The measurements compare both the code and the compiler setting together.

```powershell
cargo test --release --locked profile_file_lookup -- --ignored --nocapture
.\tools\filtered.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.52.0\Pulse.exe -Seconds 25
```

## Process identification in 0.52

[Details and icon](artifacts/pulse.identity.system.png) · [Company search](artifacts/pulse.identity.png) · [Narrow layout](artifacts/pulse.identity.small.png) · [Verification log](artifacts/v0.52.0/verification.txt)

Press **Enter** on a process to see the file description and company alongside its executable name and icon when available. Choose **Ctrl+K → Search file information** to search by company, description or path. The company is supplied by the file author. Check the signature separately with **Alt+Enter**.

A worker checks at most 32 process identities at a time and shares version reads for identical paths in each batch. Searches use the complete snapshot, including processes outside the viewport. The cache holds only the active field and keys it by PID and creation time. Changing the term reuses the values. Switching fields or clearing the search releases them. A batch that returns after a field change cannot overwrite the current results. The standard process sampler does no file searches.

### Local verification on 2026-12-23

Two temporary programs named `StudioHost.exe` ran from different directories with different file descriptions and companies. The executable-name filter found both. Each new filter isolated the intended process, verified by opening Details and checking its full path. The test also covered rapid edits, a process exit, Apps, Manual, both themes and a 770 × 530 window. Rust tests cover PID reuse, tree context, late replies, inaccessible processes and cache cleanup.

The Windows build is 1,021.5 KiB, up 10.5 KiB. Formatting, Clippy and 170 Rust tests passed. Fourteen optional tests were skipped. The UI checks included both themes, all 13 sidebar pages, 1,120 live resize checks, search and selection, process actions, memory comparison and CSV export.

Across 60 alternating warm launches per build, the packaged 0.52 reached a populated list in a median 70.3 ms versus 74.3 ms for 0.51. The 95th percentiles were 108.1 and 119.6 ms. First Details including the path took a median 13.1 and 12.7 ms. The earlier 40-launch run favored 0.51 for startup, with medians of 83.6 and 73.2 ms respectively. Both versions loaded 33 modules. None of the optional libraries checked by the script loaded at startup.

Two 25-second Auto runs with 453–482 processes measured 3.12 ms/s of CPU time on 0.52 and averaged 4.37 ms/s on 0.51. Private memory ranged from 3.87 to 3.96 MiB in 0.52. These short measurements cannot establish a consistent overall speedup.

On the packaged build the first company match appeared in 200–300 ms, and changing the term in the same field took 3 ms in both runs. These are times to the expected match count. A cold read can take longer. With a company filter and Details open, the 20-second run measured 7.81 ms/s of CPU time and 4.28 MiB of private memory for 169 matches. The 35-second run measured 5.35 ms/s and 4.33 MiB for 162 matches. Both exceeded the 5 ms/s idle target in this scenario. They include process sampling and UI updates, so the results do not isolate the cost of the filter.

```powershell
.\tools\identity.ps1 -Exe .\dist\Pulse.exe -Capture -Seconds 20
```

## Live overview graphs in 0.51

With **Auto refresh** active in the foreground, the CPU and memory cards now update every second on the process list and in Recent exits. When the footer says **Auto · 5 s refresh**, it describes the process rows. Press **F5** for a fresh table. Switching between Windows, Performance, Disk and network, GPU monitor, Services and Startup apps also avoids waking the hidden process list just to change pages.

The sampler reuses the system readings it already takes to decide when to scan. A single pending reading updates only the two cards, including free memory. A graph update keeps the existing process timestamps, action permissions and CPU rankings. The next complete sample fills any gaps in the graph and merges an immediate refresh with the preceding reading. The worker keeps its regular five-second background schedule on pages with their own data sources. Manual still holds the charts on the process table.

### Local verification on 2026-12-23

[Verification log](artifacts/v0.51.0/verification.txt) · [Portable executable](artifacts/v0.51.0/Pulse.exe) · [Source archive](artifacts/v0.51.0/source.zip)

The Windows test started a temporary process while the process list was hidden. It switched pages five times in about 1.4 seconds, then returned to Manual to inspect the last snapshot. The test process had appeared in 0.50. It stayed absent in 0.51 until F5. In a separate Auto check, the graph advanced after 960 ms while the new PID was still absent. The chart held steady in Manual on both versions.

A separate test switched between Performance and Startup apps 12 times in 3.3 seconds. Two runs per version, with the order reversed, averaged 86.34 million worker-thread cycles per second on 0.50 and 3.11 million on 0.51. This 96% drop applies to background work in the switch test. The UI thread still draws each page. Total CPU time during those rapid switches averaged 69.18 and 49.66 ms/s respectively, with considerable variation between runs.

With the process table open, two paired 30-second Auto runs averaged 2.60 ms/s of CPU time on 0.51 and 3.38 ms/s on 0.50. The extra graph updates increased UI work from 3.71 to 5.26 million cycles per second. Private memory ranged from 3.84 to 3.89 MiB on 0.51 and from 3.84 to 4.06 MiB on 0.50. These short measurements cannot establish a consistent overall CPU improvement.

The Windows query still accounts for most of a scan. With 453 processes the separate collection benchmark averaged 5.84 ms for the query alone and 5.93 ms for collecting and sorting. The changes reduce how often Pulse needs that query when switching pages.

Across 50 alternating warm launches per build, the packaged 0.51 reached a populated table in a median 79.9 ms versus 78.1 ms for 0.50. The 95th percentiles were 105.8 and 94.5 ms. An earlier 40-launch comparison favored 0.51 and had more outliers for both versions. The portable build is 1,011 KiB, up 1.5 KiB.

Formatting, Clippy and 167 Rust tests passed. Fourteen optional tests were skipped during the regular run. Windows checks covered all 13 sidebar pages, 1,120 immediate resize checks, both themes, selection and redraws, Manual refresh, CPU history, App history and the standalone monitor.

```powershell
.\tools\sampling.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.50.0\Pulse.exe
.\tools\sampling.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.50.0\Pulse.exe -MeasurePages
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -Adaptive -Baseline .\artifacts\v0.50.0\Pulse.exe -Seconds 30
```

## Process menus and list refresh in 0.50

[Process menu](artifacts/pulse.menu.process.png) · [Light theme](artifacts/pulse.menu.light.png) · [More](artifacts/pulse.menu.more.png) · [Verification log](artifacts/v0.50.0/verification.txt)

Right-click a process or press **Shift+F10**. The first menu has nine actions, or ten when Pulse finds a child process. Details, pinning, family usage, tree navigation and ending a process stay on the first level.

| Menu | Commands |
| --- | --- |
| [Inspect](artifacts/pulse.menu.inspect.png) | Watch a process, inspect threads and waits, check network or GPU activity, or see hosted services |
| [File and copy](artifacts/pulse.menu.files.png) | Check file information, open the file location, or copy the path or PID |
| [Manage](artifacts/pulse.menu.manage.png) | Show windows, change CPU scheduling, or suspend or resume a process |
| [… → Go to](artifacts/pulse.menu.pages.png) | Open another page from the process list |

Use the arrow keys to enter a submenu and **Esc** to return one level. Existing keyboard shortcuts still work from the table. Pulse cancels a menu command if the selection changes while you have the menu open.

### Local verification on 2026-12-23

List now checks the previous order against the latest readings when the row count is unchanged. It moves a limited number of entries before falling back to a full sort. Filtering still runs on the complete list. Tree, Apps and Freeze order keep their existing behavior.

The table shows median time in microseconds per synthetic List rebuild sorted by memory. Light changes adjust 1% of the working sets. The last case rotates the entire input by one row before each rebuild. These timings exclude Windows process sampling and painting.

| Rows | Unchanged, 0.49 → 0.50 | Light changes, 0.49 → 0.50 | Rotated, 0.49 → 0.50 |
| ---: | ---: | ---: | ---: |
| 500 | 17.53 → 1.45 | 16.97 → 1.56 | 18.78 → 21.88 |
| 1,000 | 37.82 → 2.98 | 38.69 → 3.50 | 39.72 → 43.13 |
| 5,000 | 226.78 → 16.27 | 227.86 → 31.54 | 240.99 → 233.55 |

The extra order check costs about 3 µs in the two smaller rotated cases. A regression test compares the result with a full sort over 180 updates that include process exits, PID reuse, filters, pins and changes in sort order.

The executable is 1,009.5 KiB, up 1.5 KiB. Across 40 alternating warm launches per build, the median time to a populated table was 77.3 ms for 0.50 and 77.6 ms for 0.49. The 95th percentiles were 103.6 and 89.2 ms. Both builds used 3.68 MiB of private memory on the startup check and loaded 32 modules. The optional libraries checked by the script stayed unloaded.

Formatting, Clippy and 165 Rust tests passed. Fourteen optional tests were skipped in the regular run. The separate release benchmark used the same workload on both versions. The Windows checks covered mouse and keyboard interaction, nested menu dismissal, selection changes, both themes, all 13 sidebar pages, 1,120 immediate resize checks and returning from GPU inspection before managing a process. Suspend and resume checks used a temporary worker.

Across two 25-second and two 35-second Auto runs per version, Pulse averaged about 2.22 ms of CPU time per second in 0.50 and 2.47 in 0.49. The relative ordering changed between runs. This comparison does not establish a consistent overall speedup. The table held 435–439 processes and private memory ranged from 3.72 to 4.06 MiB in 0.50.

A separate collection test with 434 processes measured 5.41 ms of wall time for the Windows query alone and 5.07 ms for collecting and sorting. These phases run in separate loops and vary with system load. The Windows query remains much more expensive than rebuilding the list.

```powershell
.\tools\menus.ps1 -Exe .\dist\Pulse.exe -Capture
cargo test --release --locked --offline profile_list_refresh -- --ignored --nocapture
cargo test --release --locked --offline profile_collection -- --ignored --nocapture
```

## Family usage in 0.49

[Family usage](artifacts/pulse.family.png) · [Compact sidebar](artifacts/pulse.family.compact.png) · [Light theme](artifacts/pulse.family.small.png) · [Instructions](#monitoring-a-process-family) · [Verification log](artifacts/v0.49.0/verification.txt)

The monitor builds a parent index from the full process snapshot only while open. It walks the descendants iteratively, so even a long chain does not use a recursive call per child. It reuses the process sampler, enables I/O rates if needed and restores the table’s I/O setting when closed. A bounded in-memory history is discarded when the view closes. Minimizing or locking Windows clears the graphs.

### Local verification on 2026-12-23

The Windows test launched a parent, a worker and a grandchild that generated local I/O. Filtering to just the parent still produced a three-member family. Pulse detected a fourth process as it joined. The test covered metric selection, sidebar resizing, both themes, returning to the filtered selection, jumping to Tree and returning to Manual after the parent exited. Pulse refused a jump after the exit.

Formatting, Clippy and 164 Rust tests passed. Thirteen optional tests were skipped. The new tests cover nested totals, recycled PIDs, unknown links, missing readings, selection after reordering, history limits and a 5,000-process chain. The process-table, CSV export and process-tree action checks passed, as did all 13 sidebar destinations and 1,120 immediate resize checks.

The portable executable is 1,008 KiB, up 26.5 KiB. Across 40 alternating warm launches per build, the median time to a populated table was 77.1 ms for 0.49 and 75.3 ms for 0.48. The 95th percentiles were 95.0 and 91.2 ms. First search after the table appeared took a median 13.6 and 14.4 ms respectively. Both builds loaded 31 modules. The optional libraries checked by the script stayed unloaded at startup.

With the four-member test family open, the packaged build used 2.08 ms of CPU time per second on Auto and 11.46 ms/s with a fixed one-second interval. Both 30-second runs ended at 3.79 MiB of private memory. An earlier fixed-rate run measured 10.93 ms/s and 3.86 MiB. The test generates file transfers in one grandchild. These figures are for Pulse itself, excluding the fixture processes. The row count printed by the performance tool refers to the one filtered process in the underlying table.

With the default process table open, two 25-second Auto runs averaged 3.75 ms/s for 0.49 versus 2.19 ms/s for 0.48. Two 35-second runs averaged 2.24 versus 2.68 ms/s. Across 120 seconds per build and 469–492 processes, the time-weighted averages were approximately 2.87 and 2.47 ms/s. The ordering changed between comparisons, so these runs cannot establish a consistent regression or improvement. Private memory ranged from 3.71 to 3.96 MiB in 0.49 versus 3.76 to 3.89 MiB in 0.48.

```powershell
.\tools\family.ps1 -Exe .\dist\Pulse.exe -Auto -Seconds 30
.\tools\family.ps1 -Exe .\dist\Pulse.exe -Capture -Seconds 30
```

## CSV export in 0.48

[Export menu](artifacts/pulse.export-menu.png) · [Instructions](#saving-a-process-table) · [Verification log](artifacts/v0.48.0/verification.txt)

Pulse builds the CSV only on request, from the existing rows and displayed column order. The Save dialog shows the captured row count. A background thread writes a temporary file in the chosen directory, flushes it and renames it into place. If the destination is locked, Pulse reports the error and removes the temporary file when possible. Closing the window immediately after Save allows a pending write to finish.

### Local verification on 2026-12-22

The Windows test used a disposable application with a comma and a leading plus sign in its filename. It checked the disabled menu item for an empty table, Cancel, a Unicode save path, automatic file extension, Manual I/O layout, memory comparison column order and Recent exits. Changing the search during the Save dialog did not change the exported row. Rust tests also covered collapsed branches, group totals, missing data, negative deltas, quoting, formula-like text and a locked destination.

Formatting, Clippy and 159 Rust tests passed. Thirteen optional tests were skipped. The UI checks covered process-tree actions on disposable processes, process filtering and painting, all 13 main pages and 1,120 immediate resize checks.

The 981.5 KiB portable executable grew by 18 KiB. Across 40 alternating warm launches per build, the median time to a populated table was 72.3 ms for 0.48 and 78.6 ms for 0.47. The 95th percentiles were 105.5 and 107.1 ms. The median first search after the table appeared took 11.8 and 13.3 ms respectively. Both loaded 31 modules. The optional libraries checked by the startup test stayed unloaded.

In two 25-second Auto runs with 464–483 processes, the current build used 3.12 and 0.62 ms of CPU time per second versus 3.74 and 1.87 ms/s for 0.47. Private memory ranged from 3.98 to 4.17 MiB for 0.48 and 3.77 to 3.82 MiB for 0.47. These short measurements cover the default process list with no export in progress. They vary with system load and timer resolution.

```powershell
.\tools\export.ps1 -Exe .\dist\Pulse.exe -Capture
```

## End process tree in 0.47

[Dark preview](artifacts/pulse.tree-review.png) · [Light preview](artifacts/pulse.tree-review.alternate.png) · [Verification log](artifacts/v0.47.0/verification.txt)

The preview uses the full process snapshot. Pulse checks creation times so a reused parent PID cannot pull an older process into the tree. Before sending any termination request, the action worker opens all reviewed processes, checks their identities and sign-in sessions, and compares a fresh native snapshot with the approved membership and parent links. These checks add no periodic sampling.

Termination requests go to children before parents. Once requests start, they cannot be undone. Some requests can fail, and a process created after the last check can survive. Pulse never adds that new process to the approved set. The status line reports confirmed exits after waiting up to two seconds for the whole family.

### Local verification on 2026-12-22

The Windows test created a disposable parent, child, grandchild and an unrelated process with the same executable name. Searching for just the parent still showed all three family members in the preview. Cancel left them running. Clearing the selection during review also canceled approval. Adding a child while the Manual snapshot was held caused Pulse to abort the approved request. After a refresh, all four reviewed processes exited and the independent process survived. Before each approval the test checked the executable path of every target and matched its PID and name against the preview.

The 963.5 KiB executable grew by 18 KiB. In the first 20 alternating warm launches per build, the median time to a populated table was 75.6 ms for 0.47 and 69.2 ms for 0.46. A repeat with 60 launches per build measured 63.9 and 63.5 ms, with 95th percentiles of 91.3 and 91.8 ms. The larger run measured median first searches of 14.4 and 12.3 ms after the table appeared. Both builds loaded 31 modules. None of the optional libraries checked by the script loaded at startup.

With 455–472 processes, both builds used 2.34 ms of CPU time per second in each of two 20-second Auto runs. Pulse 0.47 used 3.69–3.79 MiB of private memory in these runs. These are short local measurements and will vary with load.

Formatting, Clippy and 153 Rust tests passed. Thirteen optional tests were skipped. The UI tests covered light and dark previews, Run new task, Manual refresh, File information, process-table repainting, all 13 main pages and 1,120 immediate resize checks.

```powershell
.\tools\tree.ps1 -Exe .\dist\Pulse.exe -Capture
```

## File information in 0.46

[Security tab](artifacts/pulse.security.png) · [Minimum window size](artifacts/pulse.security.small.png) · [Windows PowerShell example](artifacts/pulse.security.host.png)

The three inspector tabs share the existing window. Opening File details does not request the new token fields or full-file hash. Security queries the process’s [primary token](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ne-winnt-token_information_class) with read-only access. A worker streams the file through [Windows CNG](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptcreatehash) in 64 KiB blocks. Each new inspection has its own request identity. Superseded hashes stop between reads, and stale replies cannot replace the current result. The process sampler has no new polling work.

### Local verification on 2026-12-22

The Security tab showed the same SHA-256 values as PowerShell `Get-FileHash` for the packaged Pulse executable and Windows PowerShell. The UI test verified the active tabs, availability of Copy hash, rapid refreshes, switching processes, hiding the command line, light and dark themes and repainting at minimum size. It left the clipboard untouched. The local trust tests verified a Microsoft embedded signature and a Windows catalog signature.

Across 20 alternating warm launches per build, the median time to a populated table was 76.0 ms for 0.46 and 74.7 ms for 0.45. Median search time after the table appeared was 11.4 ms versus 14.6 ms. Both builds loaded 31 modules during the startup check. The optional libraries checked by the script, including bcrypt.dll, stayed unloaded. The portable executable is 945.5 KiB, up 8 KiB.

With the standard list open and 466–519 processes, two 20-second Auto runs averaged 5.08 ms/s of CPU time for 0.46 and 4.68 ms/s for 0.45. Two 30-second runs averaged 4.17 and 3.91 ms/s respectively. Across the 100 measured seconds per build the weighted averages were 4.53 and 4.22 ms/s. Pulse 0.46 used about 4 MiB of private memory. Some individual runs exceeded the 5 ms/s target. The order reversed in the last round, so this short comparison does not isolate a cause for the difference.

Formatting, Clippy and 149 Rust tests passed. Thirteen optional tests were skipped in the normal run, including the two trust tests run separately. The packaged build passed all 13 main pages, 1,120 immediate resize checks and the process-table smoke test. The Users and Activity tests also passed.

[Verification log](artifacts/v0.46.0/verification.txt)

```powershell
.\tools\security.ps1 -Exe .\dist\Pulse.exe -Capture
.\tools\users.ps1 -Exe .\dist\Pulse.exe
.\tools\activity.ps1 -Exe .\dist\Pulse.exe
```

## Auto refresh in 0.45

Pulse now uses the time it already records at the start of collection and in each successful process snapshot. The measurement includes time waiting for Windows, so a busy machine can move to a longer interval even when Pulse itself uses little CPU. A single slow query among two fast ones leaves the median in the fast range. The fixed rates and Manual bypass this policy.

The scheduler continues to sample system activity every second and keeps those graph readings between full scans. A spike that crosses 85% CPU now triggers collection even within a previously stable high range. The next full scan also respects the interval shown before a change in collection cost. Very short processes and resource alerts can still be missed between scans. Use **Every 1 s** when watching for brief changes.

### Local verification on 2026-12-22

With 497 rows, the Windows process query averaged 5.235 ms of elapsed time and parsing a reused snapshot averaged 0.006 ms. Reducing the number of full queries offered more potential savings than changing the parser.

For the replay below, both versions received the same aggregate CPU and memory counters. The 0.45 test simulated constant scan durations to isolate the scheduling policy. Values in the table are full scans, including startup. The cheaper path sometimes performs one extra scan to meet an advertised deadline or respond to pressure.

| Recorded probes | 0.44 | 0.45 under 5 ms | 0.45 at 5 ms | 0.45 at 10 ms |
| --- | ---: | ---: | ---: | ---: |
| 91, fluctuating load | 37 | 37 | 32 | 26 |
| 161, quieter activity | 40 | 41 | 37 | 36 |
| 61, current desktop | 19 | 19 | 16 | 15 |

Two 30-second comparisons with 494–495 processes reversed launch order between rounds. Auto CPU time averaged 2.34 ms/s for 0.45 and 3.90 ms/s for 0.44. The first round favored 0.45 and the second tied. Mean worker cycles were 7.10 versus 9.26 million/s. Both builds stayed under the 5 ms/s target on average in this short comparison. A separate 20-second check recorded 3.12 ms/s in Auto and 11.70 ms/s at one-second refresh. A test keystroke restored the fast footer in 31 ms, excluding display latency. Heavier workloads may exceed these figures.

Across 20 alternating warm launches per build, the median time to a populated table was 62.8 ms in 0.45 and 67.6 ms in 0.44. The first search after the list appeared took 14.3 ms versus 11.0 ms. The 95th percentiles for that search were 19.5 ms and 19.9 ms. These measurements vary with the desktop workload.

Formatting and Clippy passed. The Rust suite passed 146 tests with 13 ignored. The packaged build passed alert and Manual checks, the UI smoke test, all 13 main pages and all 1,120 immediate resize checks. The executable is 937.5 KiB, up 1 KiB.

[Verification log](artifacts/v0.45.0/verification.txt) · [Aggregate counters](artifacts/v0.45.0/load.txt)

```powershell
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -Adaptive -Baseline .\artifacts\v0.44.0\Pulse.exe -Seconds 30
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -Adaptive -Seconds 20
$env:PULSE_LOAD_TRACE = ".\artifacts\v0.45.0\load.txt"
cargo test --locked replay_load -- --ignored --nocapture
```

## Resource alerts in 0.44

Open **… → Resource alerts** or press **Ctrl+Shift+A** in the process table. Choose a CPU limit, a RAM limit or both. For example, choose **CPU ≥ 5%** and **RAM ≥ 512 MiB** to flag a process that reaches either limit. Both settings start off and last until you change them or close Pulse.

[Alert settings](artifacts/pulse.alerts.menu.png) · [A process above the working set limit](artifacts/pulse.alerts.png)

- The bell counts individual processes across the entire snapshot, even during a search. A process above both limits counts once. Amber markers identify the readings that triggered it. Apps group totals and Tree ancestors do not trigger alerts on behalf of their children.
- Click the bell or choose **Show matches** to replace the current search with `is:alert`. Click the bell again or press **Esc** to clear that search. Use `is:pinned is:alert` to check only your pinned processes.
- CPU is the percentage of total processor capacity used between two valid readings. RAM is the working set in binary units, including shared pages. Comparisons use unrounded readings. Missing counters never trigger alerts.
- These are in-app indicators for the latest sample. Pulse adds no timers, scans, background service, notification history or desktop messages. A short spike between samples can be missed. **Manual** holds the readings until **F5**. After a long gap, take two readings a second apart to regain CPU rates.

### Local verification on 2026-12-22

The Windows fixture crossed 64 MiB while Manual held the previous snapshot. It first appeared under `is:alert` after F5. The check covered raising and lowering the limit, separate CPU and RAM settings, a compound PID filter, clearing all alerts, clicking the bell at three window widths and removing the exited fixture on live refresh. Rust tests also cover unavailable readings, exact limits, rounding, double counting and hierarchy context.

The isolated counter took 0.46 µs for 300 synthetic rows, 1.53 µs for 1,000 and 7.89 µs for 5,000. These measurements exclude collection, sorting and painting. Whole-app CPU time includes those costs.

| Local comparison | First configuration | Second configuration |
| --- | --- | --- |
| Two 20-second rounds at 1 s, 554–563 processes | 5% CPU and 512 MiB alerts, 13.67 ms/s | Alerts off, 12.48 ms/s |
| Two 15-second rounds at 1 s, 838–900 processes | Same alerts, 20.30 ms/s | Alerts off, 16.95 ms/s |
| Two 15-second rounds in Auto, 620–631 processes | 0.44 defaults, 7.29 ms/s | 0.43 defaults, 8.31 ms/s |
| Median time to a populated table, 20 warm launches each | 0.44 took 164.4 ms | 0.43 took 183.3 ms |

Both builds exceeded the 5 ms/s Auto target. CPU time varied across runs, and the relative order reversed between the two Auto rounds. The heavier workload also produced a first-use timeout in the initial startup test. The complete retry passed. In the 20-second rounds private memory averaged about 4.2 MiB with alerts both on and off. The portable build is 936.5 KiB, up 6 KiB from 0.43.

[Local verification log](artifacts/v0.44.0/verification.txt)

```powershell
.\tools\alerts.ps1 -Exe .\dist\Pulse.exe -Capture
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -CompareAlerts -Seconds 15
cargo test --release --locked profile_alerts -- --ignored --nocapture
```

## Manual refresh in 0.43

Choose **Manual · F5** in the refresh selector to hold the current table. The status bar shows the last sample time. Press **F5** or choose **… → Refresh now** for a single update. The amber pause icon stays in the selector until you change the rate. A sample already in progress when you choose Manual cannot replace the held rows.

The collector waits for a command without a timer. It retains the preceding counters so consecutive manual refreshes can produce CPU and I/O rates. The UI still handles input, checks action freshness, ages recent exits and finishes pending work such as icon loading. It updates stale controls once instead of repainting a held table every second.

### Local verification on 2026-12-22

The Windows fixture started a new process after switching to Manual. That process first appeared on F5. The test checked [actions after seven seconds](artifacts/pulse.manual.png), [refresh after a long gap](artifacts/pulse.manual.fresh.png), CPU availability on the next F5, removal of an exited process via the menu, navigation, minimize and restore, and the return to live sampling. With one filtered row during the 15-second idle check, workers measured 0.00 million cycles/s at the profiler's precision. Total CPU time was 1.04 ms/s, one Windows accounting tick over the run.

Two separate 20-second Auto comparisons with 564–578 processes averaged 7.42 ms/s for 0.43 versus 8.19 ms/s for 0.42. Both exceeded the 5 ms/s target on that workload. Average private memory was about 4.2 MiB for both. In 40 alternating warm launches per build, the median populated list took 115.9 ms versus 117.6 ms. The median time from list ready to first search was 13.1 ms versus 15.1 ms, while its 95th percentile rose to 28.9 ms from 22.3 ms. The portable executable is 930.5 KiB.

In two 15-second comparisons on the packaged 0.43 executable, both windows showed an unfiltered list with 544–558 rows. Launch order reversed in the second round. Manual recorded 0.00 million worker cycles/s in both rounds and 0.27 and 0.34 million UI cycles/s. Auto recorded 10.67 and 7.26 million worker cycles/s and 3.03 and 1.98 million UI cycles/s. The CPU time counter reported zero for both modes in both rounds despite the measured cycles. These short tests cannot quantify the percentage of CPU time saved.

Formatting and Clippy passed. The Rust suite passed 140 tests with 12 ignored. All 13 main pages and all 1,120 immediate resize checks passed. The packaged smoke test passed, including themes, repainting, selection and search. Earlier runs had intermittent failures during a theme change, waiting for a test process family and reopening Recent exits. The theme failure did not reproduce. The hierarchy fixture now uses one-second refresh so background Auto cannot consume the entire five-second timeout. The Recent exits test waits for the destination page before filtering. The updated exit test, memory growth, CPU history and App history checks passed.

```powershell
.\tools\manual.ps1 -Exe .\dist\Pulse.exe -Seconds 15 -Capture
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -CompareManual -Seconds 15
.\tools\profile.ps1 -Baseline .\artifacts\v0.42.0\Pulse.exe -Adaptive -Seconds 20
.\tools\startup.ps1 -Baseline .\artifacts\v0.42.0\Pulse.exe -Runs 40 -Inspect -Modules
```

## Startup and process collection in 0.42

Pulse now creates **Actions** and **Inspect threads** when a selection first needs them. Opening **Details** creates its four controls. Pulse keeps these controls for later use, applies the current display scale and theme, and registers the tooltips once. This saves six native child windows on launch and shifts some work to the first selection and inspection.

In 16 diagnostic launches of 0.41, the median first scan took 7.3 ms and overlapped window creation. Setting up the controls after the main window was created took 22.6 ms at the median. These measurements start inside the app and exclude the time Windows spends loading the executable.

When processes exit, their positions in the recycled snapshot can shift. If the current slot belongs to a different process, the collector checks up to eight later slots for a matching PID and creation time. It compares the full name before keeping the old search text. It reads all counters from the new snapshot. Larger changes fall back to decoding the incoming name. The collector adds no persistent index, queries or timers.

### Local comparison on 2026-12-22

A replay used 512 synthetic process records. Each entry below is the median of nine batches of 500 parses, excluding the setup for each parse. The baseline uses the original 0.41 parser in the same benchmark harness.

| Missing rows at the start of the new snapshot | 0.41 parser | 0.42 parser |
| --- | ---: | ---: |
| None | 6.75 µs | 6.66 µs |
| One | 28.06 µs | 7.60 µs |
| Four | 28.58 µs | 8.18 µs |

The separate live collector benchmark with 454 processes measured 5.15 ms of wall time for the Windows query alone and 0.006 ms to parse reused rows. The query still dominates full scans. These parser savings do not establish a reduction in Windows query cost.

The startup test alternated 60 warm launches per build. It checked the first search, selected the test instance by exact PID and verified its full executable path in Details. Times are milliseconds. Tail measurements use the 95th percentile.

| Checkpoint | 0.41 median | 0.42 median | 0.41 p95 | 0.42 p95 |
| --- | ---: | ---: | ---: | ---: |
| Launch to populated list | 71.4 | 66.9 | 93.9 | 104.8 |
| Launch through first search | 85.0 | 81.6 | 110.2 | 124.8 |
| First search after list ready | 14.6 | 13.4 | 21.7 | 22.5 |
| First selection | 2.5 | 3.2 | 3.6 | 6.4 |
| First Details including path | 10.7 | 12.3 | 14.8 | 25.5 |

The executable grew from 927 to 928.5 KiB. Both builds loaded 32 modules with none of the optional libraries checked.

A second test alternated 100 warm launches per build using the packaged 0.42 executable. The median populated list improved again, from 73.0 to 69.7 ms. The 95th percentile changed direction, from 100.3 to 98.4 ms. Median launch through first search fell from 87.7 to 81.9 ms, although the 95th percentile rose from 115.7 to 123.6 ms. First selection took 3.2 ms versus 2.5 ms, and opening Details took 12.4 ms versus 10.6 ms at the median. These runs show a consistent tradeoff in median timings. They do not establish better worst-case launch latency.

At fixed one-second refresh with 445 rows, two 20-second rounds averaged 8.59 ms/s CPU for 0.42 and 8.20 ms/s for 0.41. Worker cycles were nearly identical at 18.72 and 18.71 million/s respectively. Both builds exceeded the 5 ms/s target in this mode. The launch order reversed between rounds.

At the default Auto refresh setting with 443–446 rows, two 25-second rounds averaged 0.94 ms/s CPU and 4.14 MiB private memory for 0.42, compared with 1.87 ms/s and 4.28 MiB for 0.41. Both were below the CPU target. The coarse Windows CPU timer and changes in system activity make these short runs unsuitable for estimating a percentage improvement.

Formatting and Clippy passed. The Rust suite passed 139 tests with 12 ignored. The new test covers an exit, a name change, PID reuse and fresh counters in one batch. The live checks covered all 13 sidebar pages, first selection, Details reuse, tooltip counts, both themes, growth filters, I/O, Recent exits and all 1,120 immediate resize comparisons.

To repeat the measurements in Windows PowerShell, use a saved 0.41 executable and a release build of this version.

```powershell
$previous = '.\artifacts\v0.41.0\Pulse.exe'
.\tools\startup.ps1 -Baseline $previous -Runs 60 -Inspect -Modules
.\tools\startup.ps1 -Exe .\dist\Pulse.exe -Baseline $previous -Runs 100 -Inspect -ShowSamples
.\tools\profile.ps1 -Baseline $previous -Seconds 20
.\tools\profile.ps1 -Baseline $previous -Adaptive -Seconds 25
cargo test --release --locked profile_row_reuse -- --ignored --nocapture
```

## Table redraws in 0.41

Pulse checks which cells Windows needs before drawing a row. A rectangular update uses the clipping bounds directly. For scattered updates Pulse checks the individual cells inside those bounds, including columns that have moved or scrolled partly out of view. Row backgrounds, selection stripes and heat tints now use the same Windows drawing queue as the text. Recent exits also skips formatting and drawing clipped cells. Sampling intervals, search rules and history limits are unchanged.

### Local comparison on 2026-12-21

Repeating the 0.40 versus 0.39 comparison with 476–477 processes gave nearly equal CPU times. In two 15-second rounds at one-second refresh, 0.40 used 13.53 and 10.41 ms/s versus 13.51 and 10.40 ms/s for 0.39. The earlier gap did not reproduce here. A separate collector test on 0.40 with 477 processes spent 6.04 ms of CPU time per Windows query and 0.008 ms parsing reused rows. These measurements do not establish the cause of the earlier difference.

The table reports millions of UI thread cycles per operation. The repaint test used the median of four round medians with 65 frames each. Search used three rounds of 12 samples and included every prefix and clearing the field. Both tests alternated launch order.

| Operation | 0.40 | 0.41 | Reduction |
| --- | ---: | ---: | ---: |
| Scattered cells | 1.266 | 1.116 | 12% |
| Four numeric columns | 1.851 | 1.483 | 20% |
| Full table body | 3.829 | 3.485 | 9% |
| Search for `pulse.exe` and clear | 35.92 | 34.88 | 3% |
| Search for `12345` and clear | 37.47 | 36.55 | 2% |

At fixed one-second refresh with 458–460 rows, the UI used fewer cycles in both 25-second rounds. The mean fell from 4.20 to 3.65 million cycles/s. Worker cycles were similar at 18.84 and 18.94 million/s. Total CPU changed direction between rounds. Pulse 0.41 used 6.87 and 5.00 ms/s versus 5.62 and 8.74 ms/s for 0.40. The average for 0.41 remains above the 5 ms/s goal at this rate.

With Auto refresh and 459–463 rows, both builds stayed below the 5 ms/s goal in two 30-second rounds. Mean CPU time was 2.08 ms/s for 0.41 versus 1.82 ms/s for 0.40, a difference of one 15.6 ms CPU accounting tick across the two rounds. Mean private memory was 4.08 MiB versus 4.23 MiB. Auto responds to desktop activity. The coarse CPU timer can report zero user time even when the thread cycle counters show work.

Warm launch results varied between runs. Times are medians in milliseconds. Each pair alternated builds. The first search measures the interval from a populated list to the response after typing `p`, excluding desktop presentation.

| Launches per build | Populated list 0.40 | Populated list 0.41 | First search 0.40 | First search 0.41 |
| --- | ---: | ---: | ---: | ---: |
| 35 | 73.1 | 74.5 | 14.2 | 17.2 |
| 70 | 82.3 | 87.7 | 16.3 | 14.9 |

The median list appeared later in both runs. In the 70-launch test, the 95th percentile for the populated list rose from 136.9 to 148.6 ms. The 95th percentile from launch through the first search was close at 160.0 and 160.9 ms. The search interval alone changed direction between tests.

The portable executable grew from 926 to 927 KiB. Both builds loaded 32 modules and none of the optional libraries checked. Run the comparisons from Windows PowerShell with a saved copy of the previous release.

```powershell
$previous = '.\artifacts\v0.40.0\Pulse.exe'
.\tools\paint.ps1 -Baseline $previous -Frames 65 -Rounds 4
.\tools\search.ps1 -Baseline $previous -Samples 12 -Rounds 3
.\tools\startup.ps1 -Baseline $previous -Runs 35 -Search -Modules
.\tools\startup.ps1 -Baseline $previous -Runs 70 -Search -Modules
.\tools\profile.ps1 -Baseline $previous -Seconds 25
.\tools\profile.ps1 -Baseline $previous -Adaptive -Seconds 30
```

Formatting and Clippy passed. The Rust suite passed 138 tests with 11 ignored. Tests cover clipping at cell boundaries, disjoint updates, reordered columns, a partially scrolled name, the empty right margin and 120 text and background pixel comparisons across four display scales. All 1,120 immediate resize checks matched. The Windows tests passed for live repainting, light and dark themes, selection, reordering, growth filters, column changes and Recent exits.

## Memory change filters in 0.40

**Ctrl+K** now offers **Private memory growth**, **RAM growth** and **New since baseline**. The first two use an editable 10 MiB threshold. Pulse compares signed byte counts before rounding. Filters use the same per-instance changes as the comparison columns. They add no new collection calls or timers. An unknown change and a process missing from the baseline both fail numeric comparisons, including equality to zero.

Run `./tools/growth.ps1 -Capture` in Windows PowerShell to check typed activation, all three presets, live matching after a 16 MiB allocation, selection clearing on reset, switching to Recent exits and back, and a process launched after the baseline. The test saves [the initial prompt](artifacts/pulse.growth.start.png), [waiting for growth](artifacts/pulse.growth.watch.png), [a matching process](artifacts/pulse.growth.png) and [a new process at narrow width](artifacts/pulse.growth.new.png).

### Local comparison on 2026-12-21

| Measurement | 0.39 | 0.40 |
| --- | ---: | ---: |
| Median time to populated list | 80.4 ms | 81.3 ms |
| 95th percentile time to populated list | 126.3 ms | 124.7 ms |
| Median launch through first search | 97.8 ms | 96.7 ms |
| 95th percentile launch through first search | 139.3 ms | 139.0 ms |
| Median time from list ready to first search | 16.0 ms | 15.1 ms |
| 95th percentile time from list ready to first search | 23.3 ms | 25.1 ms |
| Executable size | 924.5 KiB | 926 KiB |

The startup probe alternated 35 warm launches per build and typed `p`. It stops when the filtered list responds and excludes desktop composition. These results are close and the sample is small for estimating tail latency. Both builds loaded 33 modules and none of the optional libraries checked.

At one-second refresh, the unfiltered default view used more CPU time in all four paired runs with 555–577 processes. Two 15-second rounds averaged 13.54 ms/s for 0.40 and 11.45 ms/s for 0.39. Two 30-second rounds averaged 13.54 ms/s versus 11.71 ms/s. Private memory in the longer runs averaged 4.31 MiB versus 4.29 MiB. Launch order reversed within each pair. The cause of the CPU difference is unresolved. The default table had no active comparison or growth query.

For a separate measurement of just the new filter, run `cargo test --release --locked profile_view -- --ignored --nocapture`. The benchmark increases private commit by 16 MiB for one in four synthetic processes, then checks that `privatedelta>=10MiB` finds exactly those rows. The median time for one filtering pass was 1.79 µs at 300 rows, 5.98 µs at 1,000 and 33.75 µs at 5,000. These figures exclude collection, baseline capture, change calculation, sorting and painting.

Formatting and Clippy passed. The Rust suite passed 137 tests with 11 ignored. All 1,120 immediate resize checks matched. An initial smoke test timed out waiting for a thread-count reorder. The fixture now accounts for different initial thread counts and acknowledges thread creation before Pulse refreshes. The updated smoke test passed on both the candidate and the packaged release.

## Memory comparison in 0.39

The comparison stores a fixed set of working set and private commit readings keyed by PID and creation time. Each refresh compares the latest snapshot with that set before sorting. The baseline does not grow as new processes arrive. Pulse reuses the process readings from the regular scan. There are no additional polling timers or per-process handle requests. The default view allocates no baseline.

Run `./tools/memory.ps1 -Capture` in Windows PowerShell to launch a temporary parent and two child processes. The test allocates 16 MiB in the parent and checks the change column, sort order, selection, filter, navigation to Recent exits, narrow layout, reset and return to normal columns. The two previews are `artifacts/pulse.memory.png` and `artifacts/pulse.memory.small.png`.

### Local comparison on 2026-12-21

`./tools/profile.ps1 -CompareMemory -Seconds 20` ran both layouts at one-second refresh with 800–835 process rows. The second round reversed the launch order. This measures the whole layout including the different sort orders.

| Measurement | Default layout | Compare memory |
| --- | ---: | ---: |
| Private memory, round 1 | 5.01 MiB | 4.72 MiB |
| Private memory, round 2 | 4.67 MiB | 5.02 MiB |
| CPU time, round 1 | 20.03 ms/s | 17.10 ms/s |
| CPU time, round 2 | 20.22 ms/s | 21.86 ms/s |

The two layouts averaged 4.84 and 4.87 MiB private memory. Differences changed direction between runs, so these short samples cannot isolate the cost of the baseline.

In a separate comparison against 0.38, the first 15-second Auto round showed 826 rows in both windows and 17.70 ms/s CPU for 0.39 versus 12.46 ms/s for 0.38. The second round ended with 145 versus 822 rows. The cause was unclear, so the two rounds cannot support a comparison of Auto performance. The profiler now checks that both windows end on the unfiltered List view.

A repeat at fixed one-second refresh with 813–816 rows averaged 19.09 ms/s CPU time and 4.80 MiB private memory for 0.39 versus 19.07 ms/s and 4.92 MiB for 0.38. These are averages of two 15-second rounds with reversed launch order.

The portable build grew from 917.5 to 924.5 KiB. Formatting and Clippy passed. The Rust suite passed 134 tests with 11 ignored. The live comparison test, all 15 columns, switching layouts, light and dark themes, search, F3 navigation and repaint checks passed. All 1,120 immediate resize comparisons matched.

## Search and match navigation in 0.38

When typing leaves the selection and empty state unchanged, Pulse updates the list and the result count. The top of the window uses a buffer sized to the area being painted. CPU and memory graphs, sidebar branding and the footer stay untouched when the change is confined to the heading. Full redraws still handle layout changes. Tree and Apps remember which visible rows matched during filtering, so F3 can skip context rows without running the search again.

To check the rendering, run `./tools/smoke.ps1 -CheckPaint`. It compares the live heading and footer against full redraws after name, PID, empty, invalid and pinned searches. The hierarchy fixture checks that F3 skips the Apps heading, wraps and preserves the query. `./tools/age.ps1` checks that navigating to an exited process keeps its actions unavailable.

### Local comparison on 2026-12-21

`./tools/search.ps1` counted UI thread cycles while entering each prefix of a query and clearing it. Two rounds ran in opposite order with ten samples per build per round. Each value below is a round median in millions of cycles. Lower values mean less UI work.

| Query | 0.37 | 0.38 |
| --- | ---: | ---: |
| `pulse.exe` | 78.60 / 83.15 | 79.30 / 59.37 |
| `12345` | 72.76 / 80.70 | 65.84 / 64.36 |

PID search used fewer cycles in both rounds. Name search was essentially flat in the first round and faster in the second. The executable grew from 916.5 to 917.5 KiB.

Two attempts at a longer comparison ended early, one with an access error and another waiting for the baseline window under memory pressure. A seven-launch check after that gave median first-search times of 16.1 ms for 0.37 and 21.1 ms for 0.38. Once available memory recovered, the following 25 warm launches per build completed from versioned folders with alternating launch order.

| Measurement | 0.37 | 0.38 |
| --- | ---: | ---: |
| Median time to populated list | 122.0 ms | 120.1 ms |
| Median launch through first search | 138.4 ms | 138.8 ms |
| 95th percentile launch through first search | 289.6 ms | 350.0 ms |
| Median first search after list ready | 15.0 ms | 19.9 ms |
| 95th percentile first search after list ready | 39.0 ms | 35.4 ms |

Median end-to-end time was nearly unchanged. The median after the list appeared was slower, while the 95th percentile for that part improved. Desktop load varied considerably. These measurements do not establish an overall speedup.

Formatting and Clippy passed. The Rust suite passed 131 tests with 11 ignored. The packaged build passed the age and exit checks, live search pixel comparisons, F3 navigation, theme and hierarchy tests and 1,120 immediate resize comparisons. The full UI smoke run passed on retry after timeouts waiting for fixture creation and reordering.

## Process age in 0.37

Pulse reads the system clock once per snapshot and uses each process’s existing creation timestamp. This adds no process handles, scans or timers. Filtering uses whole seconds. The Age display updates by the second during the first hour, by the minute during the first day and by the hour thereafter. Pulse only formats visible timestamps. The default table keeps its existing columns.

Run `./tools/age.ps1 -Capture` to check the two age presets with a temporary parent and two child processes. The test checks newest-first ordering, live Age repainting, automatic removal at the threshold, selection clearing and the exit record. It saves wide and narrow previews in `artifacts/pulse.age.png` and `artifacts/pulse.age.small.png`.

### Local comparison on 2026-12-21

| Measurement | 0.36 | 0.37 |
| --- | ---: | ---: |
| Median time to populated list, two rounds | 86.6 / 104.2 ms | 88.5 / 110.5 ms |
| 95th percentile time to populated list | 122.5 / 191.7 ms | 155.2 / 259.0 ms |
| Median launch through first search | 106.4 / 125.8 ms | 110.4 / 134.4 ms |
| 95th percentile launch through first search | 151.0 / 203.1 ms | 168.0 / 276.8 ms |
| Executable size | 914 KiB | 916.5 KiB |

Each round alternated 50 warm launches per build. The new build was slower in both rounds, especially at the 95th percentile. A third comparison used 75 launches per build, started with 0.36 and ran both copies from versioned artifact folders. The populated list took 104.7 ms median and 226.5 ms at the 95th percentile for 0.37, versus 105.9 and 245.2 ms for 0.36. Launch through first search took 132.5 and 318.1 ms for 0.37, versus 131.5 and 270.9 ms for 0.36. The slower first-search tail persisted across all three runs. The probe stops when the controls respond and excludes desktop composition. Both builds loaded 33 modules with no optional libraries.

Two paired 20-second Auto runs with 502–509 processes averaged 4.22 MiB private memory for each build. CPU time varied across runs, from 3.12 to 5.47 ms/s for 0.37 and 3.90 to 10.92 ms/s for 0.36. The build with lower CPU use changed between rounds.

To measure the cost of the new layout, run `./tools/profile.ps1 -CompareNewest -Seconds 20`. With 501–590 processes at one-second refresh, Newest first averaged 11.72 ms of CPU time per second and 4.36 MiB private memory. The default layout averaged 9.76 ms/s and 4.50 MiB. The comparison includes sorting by start time and repainting visible ages. Both comparisons reversed launch order in the second round.

The Rust suite passed 129 tests with 11 ignored. Column changes, the age and exit tests, all 13 navigation destinations and live repaint checks passed. Both resize runs matched 1,120 of 1,120 control images each. The immediate resize run needed one retry after a timeout opening Details.

## Run new task in 0.36

The native dialog opens on demand. Pulse uses the existing action worker and passes a full application path and a separate argument line to [CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw). It reads the creation time from the returned process handle, closes both handles and requests a fresh process sample. Automatic selection waits up to two seconds for the PID and creation time to match. It leaves the previous selection alone if the instance cannot be verified.

Run `./tools/launch.ps1 -Exe ./dist/Pulse.exe -Capture` to test the dialog with a temporary executable. It records only its own arguments and working directory in the test folder. The test checks error recovery, cancel, browsing, quoted paths, Unicode, keyboard submission, process selection and staying on Services with automatic selection disabled.

### Local comparison on 2026-12-21

| Measurement | 0.35 | 0.36 |
| --- | ---: | ---: |
| Median time to populated list | 106.0 ms | 102.5 ms |
| 95th percentile time to populated list | 297.3 ms | 228.8 ms |
| Median launch through first search | 124.6 ms | 122.9 ms |
| 95th percentile launch through first search | 359.4 ms | 241.3 ms |
| Executable size | 894.5 KiB | 914 KiB |

The startup probe alternated 50 warm launches per build. Both builds had individual launches over one second. Timings stop when the controls respond and exclude desktop composition. Both builds loaded 33 modules and none of the optional libraries checked by the probe.

With 546–601 processes, four paired 20-second Auto runs averaged about 4.65 MiB private memory and 5.47 ms of CPU time per second for 0.36. The 0.35 averages were 4.46 MiB and 5.66 ms/s. CPU use changed direction between rounds. The launcher adds no polling to the ordinary process list.

The Rust suite passed 125 tests with 11 ignored. The launcher test passed twice after the test was updated to identify the native file picker independently of the launcher. Sidebar keyboard focus timed out on the first attempt and passed on rerun across all 13 pages. Both resize runs matched all 1,120 control images each. The process, window and live repaint smoke tests passed.

## Managing individual windows in 0.35

The old process action asked the first visible, unowned window to close. Pulse now lets you choose the document. The row menu offers **Switch to window**, **Show in tree** and **Close window**. The last action is unavailable for unresponsive windows, unverifiable owners and titles at the capture limit.

Pulse checks the selection when a menu or confirmation closes. The action worker checks the process, creation time, window handle, thread, title and responsiveness again before sending `WM_CLOSE`. A changed title cancels the request, even if the same window is still open. The worker waits up to 1.5 seconds for a response. A timeout does not guarantee that the application will ignore the request.

Run `./tools/windows.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to test two windows on the same thread. The test verifies cancellation, a title change during confirmation, a successful close of one window, survival of its sibling, and the remaining window’s owner in Tree.

### Local comparison on 2026-12-21

| Warm launch measurement | 0.34 | 0.35 |
| --- | ---: | ---: |
| 40 launches, median to populated list | 138.5 ms | 129.1 ms |
| 40 launches, 95th percentile | 383.7 ms | 492.1 ms |
| 40 launches, median through first search | 168.7 ms | 164.2 ms |
| 40 launches, first search 95th percentile | 415.4 ms | 519.3 ms |
| 50 launches, median to populated list | 126.3 ms | 115.9 ms |
| 50 launches, 95th percentile | 419.1 ms | 252.4 ms |
| 50 launches, median through first search | 150.5 ms | 140.9 ms |
| 50 launches, first search 95th percentile | 452.2 ms | 267.7 ms |

Each round alternated the two executables with equal launch counts per version. Pulse 0.35 had lower medians in both rounds. The 95th percentile changed direction between runs, and individual launches exceeded a second for both versions. These measurements reflect control readiness on this machine and exclude presentation time. Neither version loaded any of the optional libraries checked by the probe.

In four paired 20-second Auto runs with 585–602 processes, 0.35 averaged 4.53 MiB private memory and 8.59 ms of CPU time per second. The 0.34 averages were 4.66 MiB and 8.00 ms/s. CPU use varied between rounds, with 0.35 higher twice, lower once and tied once.

The portable executable grew from 889 to 894.5 KiB. No new dependencies, timers or persistent background tasks were added. The Windows page reads CPU and working set from the existing process snapshot. With two filtered documents during a 20-second check, it used 4.58 MiB private memory and 3.90 ms of CPU time per second.

The Rust suite passed 122 tests with 11 ignored. The two-document test passed with both mouse and keyboard menus, including its confirmation text and default Cancel button. All 13 main pages passed navigation checks. Both immediate and delayed resize runs matched all 1,120 control images each. The smoke test passed live repaint checks, theme switching and process navigation.

## Window search in 0.34

The Windows page shares the existing action worker and timer. It requests titles only while the page is open and slows the hidden process list to a five-second interval. Leaving the page invalidates outstanding replies. No new service, permanent thread or external library is required.

Run `./tools/windows.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to open two temporary documents in one process. The test filters by title, PID and executable, verifies both window actions, restores the minimized document, removes a closed window and checks the selected process's executable path in Tree. The captures use only the filtered test documents. The general navigation test skips screenshots of the unfiltered Windows page.

### Local comparison on 2026-12-21

| Measurement | 0.33 | 0.34 |
| --- | ---: | ---: |
| Median time to populated list | 84.5 ms | 83.9 ms |
| 95th percentile time to populated list | 124.5 ms | 117.0 ms |
| Median launch through first filtered list | 97.3 ms | 96.0 ms |
| 95th percentile launch through first filtered list | 141.4 ms | 153.6 ms |
| Executable size | 867.5 KiB | 889 KiB |

The startup probe alternated 40 warm launches per version on the same machine. The medians were close. The slower filtered launches took longer in 0.34. Both builds loaded 31 modules and none of the optional libraries checked by the probe. These timings end when the controls respond and exclude desktop composition.

With 603–612 processes, two paired 20-second Auto runs averaged 4.17 MiB private memory and 3.52 ms of CPU time per second for 0.34. The 0.33 averages were 4.31 MiB and 4.68 ms/s. CPU use was nearly identical in the first round and varied in the second. In a separate 20-second run on the Windows page with two filtered documents, Pulse used 4.23 MiB private memory and 3.90 ms/s.

The Rust suite passed 121 tests with 11 ignored. Navigation passed at expanded, collapsed and minimum width on all 13 pages. An initial rapid resize run caught Copy path, Open location and Inspect threads switching to their disabled colors. The saved images showed intact icons and labels. Both immediate and 95 ms resize checks subsequently matched all 1,120 reference images per run.

## Pinned processes and keyboard navigation in 0.33

Pinning uses the existing snapshots and adds no worker, timer, process handle or disk storage. With no pins the sampler skips the membership check. The List view keeps pinned rows together after applying the normal sort. The sidebar updates its count on pin, unpin and exit.

Run `./tools/workspace.ps1 -Exe ./dist/Pulse.exe -Capture` to check pinning a disposable process, clearing search, unpinning, restoring the selection after inspection and finding the exited process in Recent exits. The navigation test in 0.33 covered all 12 pages and checked that moving keyboard focus leaves the active page unchanged until Enter.

### Local comparison on 2026-12-21

| Measurement | 0.32 | 0.33 |
| --- | ---: | ---: |
| Median time to populated list | 93.2 ms | 90.9 ms |
| 95th percentile time to populated list | 114.6 ms | 139.1 ms |
| Median launch through first filtered list | 112.7 ms | 112.1 ms |
| 95th percentile launch through first filtered list | 132.1 ms | 152.3 ms |
| Executable size | 858 KiB | 867.5 KiB |

Across 40 alternating warm launches per build, the median changed little and the slowest launches were less consistent. Neither build loaded any optional libraries checked by the startup probe. With no pins and 557–567 processes, two paired 20-second Auto runs averaged 4.30 ms of CPU time per second and 4.38 MiB private memory for 0.33, compared with 3.90 ms/s and 4.49 MiB for 0.32. The CPU result changed direction between rounds.

The Rust suite passed 118 tests with 11 optional tests ignored. Windows denied TCP connections to IPv6 loopback on this host. The test verified both connected endpoints on IPv4 and checked IPv6 listening and UDP sockets. The network UI test passed using a separate IPv4 fixture. Both resize runs passed all 1,120 control comparisons per run.

## Shared navigation and process details in 0.32

The left sidebar uses 174 device-independent pixels when expanded and 56 when collapsed. Below 932 pixels of client width it switches to icons and leaves the full list of pages available through the menu. The active item stays highlighted. Performance, Disk and network and Logical processors share the main window and preserve maximization. Changing the sidebar width leaves the current page open.

Run `./tools/navigation.ps1 -Exe ./dist/Pulse.exe` in Windows PowerShell to check all 11 destinations. The test visits every page at three sizes, checks the active item and the absence of a Back button, then exercises keyboard focus, rapid switching, maximized charts and restoration of the process filter, selection and details. Add `-Capture` to save local screenshots in `artifacts`. They may contain process names, paths, services and user names.

The first process scan starts before Windows creates the main window. The UI collects any early result from the existing sample slot after attaching the window. Direct monitor launches still skip process enumeration.

### Local comparison on 2026-12-21

| Measurement | 0.31 | 0.32 |
| --- | ---: | ---: |
| Median time to populated list | 96.5 ms | 102.3 ms |
| 95th percentile time to populated list | 145.6 ms | 148.0 ms |
| Median launch through first filtered list | 111.3 ms | 114.6 ms |
| 95th percentile launch through first filtered list | 161.2 ms | 159.5 ms |
| Executable size | 853 KiB | 858 KiB |

Each build ran 40 alternating warm launches. The earlier scan did not produce a measurable launch speedup on this desktop. Both builds loaded 31 modules and none of the optional libraries checked by the probe. A separate experiment installing tooltips on first mouse movement produced inconsistent results. The packaged build sets them up immediately after the first window update.

In two paired 30-second Auto runs with 625–629 processes, 0.32 used 5.21 and 2.08 ms of CPU time per second and 4.39 and 4.18 MiB of private memory. The corresponding 0.31 results were 5.73 and 5.20 ms/s and 4.24 and 4.59 MiB. The launch order was reversed in the second round. These short measurements vary with desktop load.

## Navigation and thread inspection in 0.31

The sidebar uses native Windows buttons with text labels and [Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font). In 0.31, windows narrower than 932 device-independent pixels moved the destinations into a menu beside **Processes**. The sidebar, table and inspector share the same window and process sampler.

The thread inspector checks the process ID and creation time, enumerates threads and validates each thread's owning PID. It uses [GetThreadWaitChain](https://learn.microsoft.com/en-us/windows/win32/api/wct/nf-wct-getthreadwaitchain) on a dedicated worker created on demand. Pulse does not enable debug privileges. It ignores late results after leaving the view and uses thread IDs together with creation times to preserve selection when refreshing. The main process list does no thread inspection at startup or on a timer.

### Local verification on 2026-12-21

| Measurement | 0.30 | 0.31 |
| --- | ---: | ---: |
| Median time to populated list | 75.9 ms | 91.7 ms |
| 95th percentile time to populated list | 100.8 ms | 163.5 ms |
| Median launch through first search | 97.6 ms | 111.3 ms |
| 95th percentile launch through first search | 128.6 ms | 190.6 ms |
| Mean CPU time per second in Auto | 3.64 ms | 3.39 ms |
| Mean private memory in Auto | 4.56 MiB | 4.43 MiB |
| Executable size | 811 KiB | 853 KiB |

Each build ran 50 alternating warm launches. The populated list took 15.8 ms longer at the median and 62.7 ms longer at the 95th percentile in this comparison. Both builds loaded 33 modules, with none of the five optional DLLs checked by the startup probe. Across 12 separate instrumented launches, creating the new navigation and inspector controls alone took about 4 ms at the median. That measurement excludes drawing and cannot explain the entire change.

The two paired 30-second Auto runs had 545–547 processes. Version 0.31 used 4.17 and 2.60 ms/s of CPU time. Version 0.30 used 4.68 and 2.60 ms/s. The launch order was reversed in the second round. Both means were below the 5 ms/s goal on this desktop. The difference is small and varies with the workload.

Run `./tools/workspace.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to check the sidebar, compact navigation, filters and wait inspector. The fixture creates a worker waiting for a mutex. The captured chain identified the mutex and owning thread and disappeared after release. The separate responsiveness test detected the stalled window in about six seconds, identified its window thread and checked recovery. Omit `-Capture` to skip screenshots containing local process information.

The 0.31 checks passed 114 Rust tests, formatting and Clippy. Eleven optional tests were skipped. The resize harness compared 2,240 live control images across both themes, with and without a settling delay. It also checked sidebar visibility and table overlap. One smoke run timed out waiting for a private memory repaint. The complete rerun passed, including live private memory changes. The cause of the timeout was not isolated.

## Auto refresh and App history in 0.30

On this desktop with 494 processes, the Windows process query took about 6.67 ms of CPU time per scan. Parsing with row reuse took about 0.008 ms. Pulse now reduces the number of full queries during prolonged fluctuations. It still checks system counters every second in foreground Auto and maintains separate baselines for graphs and process averages.

### Local verification on 2026-12-21

Replaying the same recorded system counters through both scheduling policies gave the following full scan counts. This comparison holds desktop activity constant. Real CPU cost also depends on the number of processes and threads, and on how much the UI redraws.

| Trace | 0.29 | 0.30 |
| --- | ---: | ---: |
| 91 probes over 90 seconds of fluctuating load | 75 | 37 |
| 161 probes over 160 seconds of quieter activity | 42 | 40 |

Use `./tools/record-load.ps1 -Seconds 90` to capture aggregate idle time, total time and available memory. Run `cargo test --locked replay_load -- --ignored --nocapture` to compare both policies. For a separate trace, pass `-OutputFile` and set `PULSE_LOAD_TRACE` to that path before replaying.

With the default list open and history off, 50 alternating warm launches per build produced these local timings. The list timer ends at the first successful row count. The search timer includes launch, entering **p** and painting the filtered list.

| Measurement | 0.29 | 0.30 |
| --- | ---: | ---: |
| Median time to populated list | 81.9 ms | 83.1 ms |
| 95th percentile time to populated list | 132.8 ms | 153.3 ms |
| Median launch through first search | 95.7 ms | 96.9 ms |
| 95th percentile launch through first search | 151.8 ms | 173.3 ms |
| Executable size | 786 KiB | 811 KiB |

The packaged build was 1.2 ms slower at the median and 20.5 ms slower at the 95th percentile for the populated list. Launch times varied substantially with desktop load. The separate module probe found 33 modules in each build and none of the five optional DLLs it checks.

Two paired 40-second foreground Auto runs with 492–502 processes reversed launch order in the second round. The packaged build used 4.69 and 3.12 ms of CPU time per second. Version 0.29 used 5.46 and 2.34 ms/s. Both builds averaged about 3.9 ms/s, below the 5 ms/s goal on this workload. Mean private memory was 4.27 MiB for 0.30 and 4.40 MiB for 0.29.

An earlier pair with 492–518 processes and the same sampling policy averaged 7.23 ms/s for the development build and 8.01 ms/s for 0.29. Both exceeded the goal. The trace replay shows that the new policy can reduce scan counts substantially, while the live runs show how much results depend on workload. The App history panel was closed in all four rounds. Repeat with `./tools/profile.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.29.0/Pulse.exe -Adaptive -Seconds 40` if you have the local baseline.

With recording enabled, updating the App history totals took 18.44 µs at 500 synthetic process rows, 34.83 µs at 1,000 rows and 188.23 µs at 5,000 rows. Each case used 150 executable names. These are medians of seven batches of 200 updates after warmup. They exclude process collection, sorting and paint. Repeat with `cargo test --release --locked profile_app_history -- --ignored --nocapture`.

The App history UI test starts three disposable processes sharing an executable name with spaces. It exercises search, navigation to the live group, exit, reset, minimize, restore and stop. The captured example showed a 16 MiB private memory increase and 343 ms of CPU time during a requested 16 MiB allocation and 350 ms of work. Screenshots include local process names. Omit `-Capture` to skip them.

## Sessions, process arguments and catalog verification in 0.29

The Users page combines the existing process snapshot with [Windows session enumeration](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsenumeratesessionsw) and [session account information](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsquerysessioninformationw). It refreshes names about every five seconds while open. Resource totals follow the chosen process refresh interval. No additional process scan runs for each account.

The command-line worker verifies PID and creation time before requesting the current command line through [NtQueryInformationProcess](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntqueryinformationprocess). This native interface can change. Pulse bounds the returned text to the allocated buffer and ignores late replies after the view closes. The command line never enters the process history.

For files without embedded signatures, Pulse asks Windows to [find a matching catalog](https://learn.microsoft.com/en-us/windows/win32/api/mscat/nf-mscat-cryptcatadminenumcatalogfromhash) and verifies the [catalog member](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_catalog_info) with the same local trust policy and file handle. Catalog lookup errors are shown separately from absent signatures.

Run `./tools/users.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to check session navigation and inspect a disposable process with quoted Unicode arguments. The Users captures include local account and process names. Omit `-Capture` to skip screenshots. Run `cargo test --locked signature:: -- --include-ignored --nocapture` to check a local embedded signature, a catalog-signed Windows binary and an unsigned test executable.

### Local verification on 2026-12-20

Pulse 0.28 and 0.29 each ran 50 warm launches in alternating order. Time to first search includes launch, entering **p**, filtering and paint. Both builds loaded 33 modules in the separate startup probe. None of the five optional DLLs monitored by the probe appeared in either default process list.

| Measurement | 0.28 | 0.29 |
| --- | ---: | ---: |
| Median time to populated list | 93.6 ms | 94.8 ms |
| 95th percentile time to populated list | 138.2 ms | 145.2 ms |
| Median launch through first search | 110.6 ms | 115.6 ms |
| 95th percentile launch through first search | 169.0 ms | 159.8 ms |
| Mean CPU time per second in Auto | 9.02 ms | 10.76 ms |
| Mean private memory in Auto | 4.36 MiB | 4.52 MiB |
| Executable size | 762 KiB | 786 KiB |

The new build was 1.2 ms slower at the median and 7.0 ms slower at the 95th percentile for the populated list. The 95th percentile time through the first search improved by 9.2 ms. The two versions were tested side by side on this desktop. Load changed between releases, so these numbers can differ from earlier comparisons.

Two paired 45-second Auto runs used the default List with 564–566 processes and reversed the launch order in the second round. The 0.29 CPU measurements were 9.37 and 12.15 ms/s, compared with 6.94 and 11.10 ms/s for 0.28. Both versions exceeded the 5 ms/s target on this workload. Auto reacts to changing desktop load. The new panels stayed closed throughout these runs.

A separate same-build comparison ran Auto alongside **Every 5 s** on 0.29 with 544 processes, reversing the launch order for a second 30-second round. Auto used 7.29 and 5.73 ms/s, averaging 6.51 ms/s. The fixed interval used 3.64 and 1.56 ms/s, averaging 2.60 ms/s. This reduced CPU time by about 60% on that workload. A five-second scan interval can miss brief spikes or short-lived processes. Repeat with `./tools/profile.ps1 -Exe ./dist/Pulse.exe -CompareEco -Seconds 30`.

Formatting, Clippy and 103 Rust tests passed. Ten optional tests or fixtures were skipped by the standard suite. Separate tests verified the embedded signature on ntdll.dll, the catalog signature on Windows PowerShell and the unsigned fixture. The release passed session drill-down, top-process navigation, quoted Unicode command inspection, automatic hiding on minimize, late reply handling, process repaint, GPU activity, suspension, recovery and 1,904 immediate and settled resize comparisons. The pointer position was unavailable during resize testing, so the harness used its default window location. Both themes passed a comparison of the live minimum-size file panel with an explicit redraw.

[Users](artifacts/pulse.users.png) · [Minimum size](artifacts/pulse.users.small.png) · [Command line](artifacts/pulse.command.png) · [Windows catalog verification](artifacts/pulse.signature.png)

## Responsiveness and signature checks in 0.28

In Apps and in live searches containing `is:hung`, the sampling worker asks Windows about each visible top-level window with [IsHungAppWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-ishungappwindow). Pulse skips ghost windows, checks the process creation time and rechecks window ownership before marking the row. The check sends no messages to the target. Other List and Tree searches skip window enumeration. The default sampling intervals are unchanged.

Opening **File information** runs [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust) on the file worker with [cache-only retrieval](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_data). Only a zero return code shows **Verified**. The file handle denies writes and deletion while the check runs. Each refresh uses a new request identity so a late reply cannot replace newer information.

Pulse now requests [file drops through the window style](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles) when it creates the main window. The release delay-loads the disk counter, version resource, trust provider and certificate libraries. The ordinary table does no file verification.

Run `./tools/responsiveness.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to test a disposable window with a blocked message loop. The check covers the filter preset, Apps, List and recovery. The optional screenshot of file information uses the script host by default. Pass `-InspectPid` to capture a different test process. Run `cargo test --locked verify_local_windows_binary -- --ignored --nocapture` to verify a local Microsoft-signed system file.

### Local verification on 2026-12-20

Pulse 0.27 and 0.28 each ran 50 warm launches in alternating order. The startup timer ends when the live list first reports rows. The search timer includes startup, typing the letter **p** and painting the filtered list.

| Measurement | 0.27 | 0.28 |
| --- | ---: | ---: |
| Median time to populated list | 76.9 ms | 73.1 ms |
| 95th percentile time to populated list | 107.8 ms | 100.9 ms |
| Median launch through first search | 97.6 ms | 93.3 ms |
| 95th percentile launch through first search | 128.5 ms | 115.5 ms |
| Mean CPU time per second in Auto | 2.60 ms | 3.30 ms |
| Mean private memory in Auto | 4.71 MiB | 4.49 MiB |
| Executable size | 753.5 KiB | 762 KiB |

Before the file-drop change, a separate 50-launch comparison showed a slower median in the development build (113.9 ms versus 104.7 ms). Desktop load varied between comparisons. In a separate check of the final builds, 0.28 loaded 31 modules in List and 0.27 loaded 36. Of the five optional libraries examined, 0.27 loaded PDH, Version and Shell32. None of the five appeared in the 0.28 list. To repeat the module check after timing, add `-Modules` to `tools/startup.ps1`.

The Auto measurements used two paired 45-second foreground runs with 556–558 processes in List. The second round reversed the launch order. Pulse 0.28 used 2.78 and 3.82 ms/s of CPU time. Pulse 0.27 used 2.08 and 3.12 ms/s. The new build used 0.70 ms/s more CPU time in this comparison and stayed below the 5 ms/s goal in both rounds. These figures exclude the extra work of monitoring windows in Apps and inspecting a file.

Formatting, Clippy and 99 Rust tests passed. Nine optional tests or fixtures were skipped by the standard suite. The separate signature check identified Microsoft Windows on ntdll.dll. The release showed Microsoft Corporation for PowerShell 7 and found no embedded signature on the unsigned test fixture. It detected a deliberately stalled window in about six seconds at one-second refresh and removed the warning after recovery.

All 1,904 immediate and settled resize comparisons passed. The packaged app also passed live repaint and navigation checks, GPU activity, suspension and release, disk and network monitoring, file lookup and the native file picker. The smoke test now selects the fixture by exact PID and waits for its standby threads before checking sort order.

[Not responding in Apps](artifacts/pulse.hung.png) · [Verified signer](artifacts/pulse.signature.png) · [File information at minimum size](artifacts/pulse.fileinfo.small.png)

## Disk and network monitoring and efficiency mode in 0.27

The throughput view opens one [Windows performance counter query](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw) on the existing worker. It samples the two PhysicalDisk total byte counters and reads [network interface counters](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getiftable2ex). Rates use elapsed time and per-interface byte deltas. A reset on one network adapter invalidates that network interval. The process list, CPU overview and logical processor charts do no extra disk or network polling.

The scheduling panel follows [Windows Task Manager’s efficiency mode](https://devblogs.microsoft.com/performance-diagnostics/reduce-process-interference-with-task-manager-efficiency-mode/). Pulse reads the process power policy, preserves unrelated options and rechecks the original settings before applying changes. Windows applies affinity, priority and [power throttling](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) separately. If the last operation fails, Pulse attempts to restore its earlier writes and checks the result. Use **Reload** if the final values could not be verified.

The normal process list now records the time of the most recent zero CPU reading separately. Idle processes no longer need a heap allocation for a queue of zero peaks. Once the last positive peak expires, Pulse releases that queue. A zero still expires after 60 seconds, preserving the distinction between an idle process and unavailable data.

Run `./tools/throughput.ps1 -Exe ./dist/Pulse.exe -Seconds 20 -Capture` to exercise direct startup, chart updates, resizing, theme changes and navigation. Run `./tools/performance.ps1 -Exe ./dist/Pulse.exe -Capture` to check efficiency mode on a disposable process. The test verifies cancellation, Low priority with EcoQoS, return to Normal priority with automatic power management, and unchanged processor affinity. To check the local counters directly, use `cargo test --locked live_traffic -- --ignored --nocapture`.

### Local verification on 2026-12-20

Pulse 0.26 and 0.27 ran 50 warm launches each in alternating order. CPU and memory figures are the means of two paired 45-second foreground Auto runs with 633–647 processes. The second round reversed the launch order. Both new features stayed closed.

| Measurement | 0.26 | 0.27 |
| --- | ---: | ---: |
| Median time to populated list | 80.8 ms | 81.4 ms |
| 95th percentile time to populated list | 116.1 ms | 136.8 ms |
| Median launch through first search | 98.1 ms | 97.1 ms |
| 95th percentile launch through first search | 155.6 ms | 160.2 ms |
| Mean CPU time per second in Auto | 8.68 ms | 6.77 ms |
| Mean private memory in Auto | 4.78 MiB | 4.77 MiB |
| Executable size | 727 KiB | 753.5 KiB |

The 0.27 median populated list took 0.6 ms longer. The 95th percentile increased by 20.7 ms. Pulse 0.27 used 6.94 and 6.60 ms/s of CPU time, compared with 11.10 and 6.25 ms/s for 0.26. The faster build varied by round. Both means exceeded the 5 ms/s goal. Private memory was nearly unchanged despite eliminating queue allocations for idle processes.

Two separate 20-second direct launches of the disk and network view used 1.56 and 3.12 ms of CPU time per second and 7.02 and 7.30 MiB of private memory. The test machine had one active hardware network adapter. Loading the Windows performance counters adds memory overhead to this view.

The release passed 96 Rust tests, formatting and Clippy. Eight optional tests and fixtures were skipped by the standard suite. The live counter probe ran separately. The packaged app passed all 1,904 immediate and settled resize comparisons, the process list and repaint checks, CPU and logical processor monitoring, GPU activity, file information, scheduling, suspension and automatic release. The throughput test now waits for the view transition after menu dismissal and verifies that the correct menu item is checked. Three consecutive runs passed after that test change.

[Disk and network](artifacts/pulse.throughput.png) · [Minimum size](artifacts/pulse.throughput.small.png) · [Efficiency mode review](artifacts/pulse.efficiency.png)

## Process GPU activity, suspension and executable details in 0.26

The process GPU page reuses the adapter view and its worker. It requests per-process engine time and committed bytes by segment for one selected process. The implementation uses [Windows graphics statistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) with [System Informer’s GPU queries](https://github.com/winsiderss/systeminformer/blob/master/plugins/ExtendedTools/gpumon.c) as a reference. There is no GPU scan across the process list.

File information uses [version resource translations](https://learn.microsoft.com/en-us/windows/win32/api/winver/nf-winver-verqueryvaluew) and [IsWow64Process2](https://learn.microsoft.com/en-us/windows/win32/api/wow64apiset/nf-wow64apiset-iswow64process2) on demand. Pulse skips version resources larger than 4 MiB. The normal list refresh does not open executable files to obtain this metadata.

Suspension uses a [Windows process state change object](https://windows-internals.com/thread-and-process-state-change/). Pulse resolves the [native functions](https://github.com/winsiderss/systeminformer/blob/master/phnt/include/ntpsapi.h) only when requested. Closing the state handle releases its suspension. Pulse disables this operation on systems where the native functions are unavailable.

Run `./tools/activity.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 15` to exercise these features on a disposable process. The fixture creates a Direct3D device when available and copies between two 4 MiB buffers for a few seconds. The profiler measures Pulse before that work starts. The test checks cancellation, verifies that the fixture stops answering a pipe while suspended and checks its response after each release. The test targets only its own fixture and Pulse instances.

### Local verification on 2026-12-20

Pulse 0.25 and 0.26 ran 50 warm launches each in alternating order. The new views stayed closed. CPU and memory figures below come from two paired 30-second foreground Auto runs with 514–532 processes. The second round reversed the launch order.

| Measurement | 0.25 | 0.26 |
| --- | ---: | ---: |
| Median time to populated list | 82.9 ms | 85.8 ms |
| 95th percentile time to populated list | 186.2 ms | 124.5 ms |
| Median launch through first search | 106.5 ms | 109.1 ms |
| 95th percentile launch through first search | 209.5 ms | 153.5 ms |
| Mean CPU time per second in Auto | 9.89 ms | 6.77 ms |
| Mean private memory in Auto | 4.73 MiB | 4.74 MiB |
| Executable size | 707.5 KiB | 727 KiB |

The median populated list took 2.9 ms longer in 0.26. The 95th percentile improved by 61.7 ms. Both builds had occasional long launches. The Auto tests yielded 7.81 and 5.73 ms/s in 0.26 and 6.76 and 13.01 ms/s in 0.25. Both builds exceeded the 5 ms/s goal in these runs.

Two additional paired 45-second Auto runs with 494–496 processes yielded 2.78 and 3.47 ms/s for 0.26, averaging about 3.1 ms/s, and 3.82 and 2.78 ms/s for 0.25, averaging 3.3 ms/s. Mean private memory was about 4.67 MiB and 4.64 MiB respectively. The 45-second runs met the CPU goal. Auto responds to system activity, so neither result is a fixed cost or a guarantee.

With the process GPU page open on an idle Direct3D fixture, the whole application used 3.12 ms of CPU time per second and 4.74 MiB of private memory over 15 seconds. The hidden table was filtered to the fixture. The Intel UHD Graphics 770 reported 0% load and 3 MiB of shared commitments at idle. Copying between two buffers raised the reading to 7.6% and 11 MiB in the captured run. This machine had one hardware GPU.

The release passed 92 Rust tests with seven optional tests and fixtures skipped, Clippy and formatting. The packaged app passed the process GPU and metadata checks, suspend cancellation, resume from a row, resume while filtered and automatic release on both normal and forced exit. The fixture answered a pipe request after each release. The other checks covered the main window, both themes, 1,904 live resize comparisons, CPU scheduling, adapter monitoring, Services, Startup apps, columns and Network.

[Process GPU activity](artifacts/pulse.activity.png) · [File information at minimum size](artifacts/pulse.fileinfo.small.png) · [Suspended process](artifacts/pulse.suspended.png)

## GPU monitoring and CPU scheduling in 0.25

The GPU page uses the existing action worker. It [enumerates adapters](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtenumadapters2), skips software devices and closes enumeration handles. Once per second it reads the selected adapter's engine running times and segment residency. Its headline follows [Microsoft’s busiest-engine approach](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/). [D3DKMTQueryStatistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) has limited public documentation. Driver support and individual readings can vary. [System Informer’s GPU monitor](https://github.com/winsiderss/systeminformer/blob/master/plugins/ExtendedTools/gpumon.c) was a useful implementation reference.

The chart retains at most 64 readings spanning up to one minute. Closing the page drops that history. Pausing, minimizing or locking stops further requests. The first reading after resuming establishes a new baseline. The process list does no GPU sampling on its own.

The scheduling page uses [SetPriorityClass](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setpriorityclass) and [SetProcessAffinityMask](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setprocessaffinitymask). These are separate Windows operations. A failure between them can leave a partial change. If Pulse cannot confirm the result, press **F5** to reload it. Pulse requests write access only after **Apply**.

Each new native process buffer counts record headers once and reserves 16 spare rows. Reused buffers grow by 128 rows when full and shrink when more than 512 slots go unused. A regression test covers growth from 640 to 641 processes and a subsequent drop to one process.

Run `./tools/performance.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to test both panels. The script changes priority and affinity only on its own disposable fixture and closes the fixture afterward. Run `cargo test --locked gpu::tests::live_adapters -- --ignored --nocapture` to inspect the local adapters and counter timings.

### Local verification on 2026-12-20

Pulse 0.24 and 0.25 ran 50 warm launches each in alternating order. Times include the first populated process list, and the search measurement includes launch time. Both new panels were closed.

| Measurement | 0.24 | 0.25 |
| --- | ---: | ---: |
| Median time to populated list | 101.8 ms | 98.3 ms |
| 95th percentile time to populated list | 182.3 ms | 190.4 ms |
| Median launch through first search | 122.2 ms | 116.6 ms |
| 95th percentile launch through first search | 198.3 ms | 217.7 ms |
| Executable size | 674 KiB | 707.5 KiB |

Median startup was 3.5 ms faster and the 95th percentile was 8.1 ms slower. Both measures vary with other activity on this PC. Use the paired 0.24 figures here when comparing these builds.

In two paired 20-second foreground Auto runs with 556–565 processes, 0.25 used 9.37 and 3.12 ms of CPU time per second. The matching 0.24 values were 8.58 and 2.34 ms/s. Mean private memory was 4.84 MiB in 0.25 and 4.82 MiB in 0.24. At this process count the new allocation policy had little effect on total private memory.

Two longer foreground Auto comparisons ran for 45 seconds each, reversing launch order with 534–546 processes. Both versions averaged about **2.6 ms of CPU time per second**, below the 5 ms/s goal. Pulse 0.25 used 2.78 and 2.43 ms/s, and 0.24 used 2.43 and 2.78 ms/s. Private memory averaged 4.71 MiB for 0.25 and 4.68 MiB for 0.24. Greater desktop activity can keep Auto at its one-second interval and raise CPU usage, as seen in the shorter runs.

The GPU panel displayed 13 engines on an Intel UHD Graphics 770. A software adapter was excluded. With the panel open for 20 seconds the full app used 4.68 ms of CPU time per second and 4.80 MiB of private memory. The test covered one hardware GPU and one processor group.

The release passed 90 Rust tests, formatting and Clippy. Seven optional tests and fixtures were skipped by the standard suite. The live GPU probe ran separately. The packaged app passed the CPU scheduling and GPU scenarios, both themes, all 1,904 immediate and settled resize comparisons, process-list repaint checks, tree navigation, Services, Startup apps, column selection and Network. The resize harness now positions its test window away from the mouse pointer so a moving button's hover highlight does not contaminate the comparison.

[GPU monitor](artifacts/pulse.gpu.png) · [CPU scheduling review at minimum size](artifacts/pulse.scheduling.small.png)

## Services and Startup apps in 0.24

Both views use the existing action worker. The process list does no service or startup enumeration until a page requests it. Services uses [EnumServicesStatusExW](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-enumservicesstatusexw) in bounded pages. The routine scan requests enumeration permission only. Navigation uses [QueryServiceStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-queryservicestatusex) and compares the host PID and creation time across two process snapshots, including one started after the service check. This works even when Windows denies opening a process handle for the host. A service that is starting, stopping or stopped has no navigable PID.

Startup apps uses [RegEnumValueW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-regenumvaluew) and [SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath). Pulse reads the inventory on demand. Only the Windows Settings action opens the fixed [Startup apps URI](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings). Show in folder selects the enumerated file in Explorer without launching it.

Unchanged service snapshots skip repainting. While a full-page panel hides the process table, Pulse defers sorting, filtering and tree construction until the table is needed again. The sampler still updates history, exit tracking and process identities. A frozen table continues tracking the order in which new processes arrive.

Run `./tools/catalog.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 15` to exercise live service enumeration, search, pause, minimum size, themes, minimize and restore, Startup apps, late replies, selection restoration and both directions of process navigation. The test filters Startup apps to SecurityHealth before capturing the image. It checks the Settings menu entry without launching Settings or changing sign-in behavior. Service names, PIDs and matching startup values can appear in screenshots.

### Local verification on 2026-12-20

Both portable builds ran 50 warm launches in alternating order. Two paired 20-second foreground Auto runs reversed launch order and observed 559–562 processes. Both new pages stayed closed during the comparison.

| Measurement | 0.23 | 0.24 |
| --- | ---: | ---: |
| Median time to populated list | 68.5 ms | 72.2 ms |
| 95th percentile time to populated list | 145.4 ms | 113.6 ms |
| Median launch through first search | 84.9 ms | 88.8 ms |
| 95th percentile launch through first search | 160.4 ms | 135.4 ms |
| Mean CPU time per second in Auto | 3.90 ms | 4.69 ms |
| Mean private memory in Auto | 4.71 MiB | 4.70 MiB |
| Executable size | 631 KiB | 674 KiB |

The populated list took 3.7 ms longer at the median and 31.8 ms less at the 95th percentile. Auto used 3.12 and 6.25 ms of CPU time per second in 0.24, compared with 1.56 and 6.24 ms/s in 0.23. The 0.24 average was below the 5 ms/s goal, though the second round exceeded it. These short measurements vary with desktop activity and Windows CPU-time accounting.

The Services view opened with 313 services. The whole application averaged 3.12 ms of CPU time per second and 4.79 MiB private memory over 15 seconds with that view open. The profiler's row count refers to the single filtered process in the hidden table.

The release passed 83 Rust tests. Six benchmarks and fixtures were skipped. Clippy and formatting passed. The packaged app passed the Services and Startup apps scenarios, process and column checks, both themes, 1,904 live resize comparisons, Network, file lookup, CPU history and recent exits. The service navigation check used the Windows RPC service. No real service or startup settings were changed.

## Network and Auto refresh in 0.23

The release delay-loads IP Helper and uses the existing background action worker for [TCP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable) and [UDP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedudptable) owner tables. Pulse verifies PID and creation time, keeps the process handle open and checks that it is still running after all four reads. A single reusable buffer handles table growth up to 16 MiB per table. Rows from other processes are discarded. Only one check is pending at a time for the current page. Late replies cannot replace a newer snapshot. Unchanged automatic replies skip repainting.

Run `./tools/network.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to launch a disposable fixture with loopback-only sockets. The test pauses the view, closes a UDP endpoint, checks the paused snapshot, refreshes manually, restores a socket and resumes. It checks both themes, minimum size, minimization, process exit and selection restoration. The Startup apps check verifies the menu entry without launching Settings or changing sign-in behavior. The screenshots are `artifacts/pulse.network.png` and `artifacts/pulse.network.small.png`.

The new Auto policy preserves one-second system checks and a maximum five-second interval between full scans. In a simulated quiet start with one probe per second, it ran four full scans in the first seven probes, down from seven. Replaying a busier 91-probe recording requested 75 scans under both policies. User input cancels the shorter warm-up.

### Local verification on 2026-12-20

These measurements compare the packaged x64 builds on one desktop. Startup used 50 alternating warm launches per build. Auto ran in two paired 20-second rounds with launch order reversed and 572–595 processes. Network was closed in both comparisons.

| Measurement | 0.22 | 0.23 |
| --- | ---: | ---: |
| Median time to populated list | 82.0 ms | 85.5 ms |
| 95th percentile time to populated list | 211.1 ms | 129.3 ms |
| Median launch through first search | 101.6 ms | 105.8 ms |
| 95th percentile launch through first search | 240.2 ms | 157.0 ms |
| Mean CPU time per second in Auto | 7.42 ms | 3.90 ms |
| Mean private memory in Auto | 4.74 MiB | 4.73 MiB |
| Executable size | 598.5 KiB | 631 KiB |

The new build was 3.5 ms slower at the median and 81.8 ms faster at the 95th percentile for the populated list. Load varies between runs. Pulse 0.23 used 3.90 ms of CPU time per second in both Auto rounds, below the 5 ms/s target on this workload. The earlier build used 7.81 and 7.02 ms/s. These short measurements include Windows CPU accounting granularity.

With Network open on a process with four loopback endpoints, the entire app averaged 10.16 ms of CPU time per second and 4.79 MiB private memory over 20 seconds. The cost of querying the four owner tables depends on all sockets on the machine.

A separate 15-second wake check saw the slower interval after 3.8 seconds and the fast interval 28 ms after a keystroke. Auto used 6.25 ms/s in this run, above the 5 ms/s goal, alongside a fixed one-second copy at 9.36 ms/s. The target is workload-dependent.

The packaged release passed 78 Rust tests, with six opt-in benchmarks and fixtures skipped. The network fixture, live process and column checks, file lookup, CPU history, recent exits and 1,904 immediate and settled resize comparisons passed. Formatting and Clippy checks passed.

## Process columns and startup in 0.22

The default live table keeps its six columns. Optional columns reuse the existing snapshot and add no polling timer. Enabling either I/O column starts rate tracking. Disabling both discards the previous counters. A new process, a reused PID, a counter decrease or a gap of eight seconds or more breaks the interval. A group shows a rate only if every member has a reading.

The native x64 snapshot exposes transfer counts in a region reserved by the public SDK. When first enabled, Pulse brackets a native scan with [GetProcessIoCounters](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getprocessiocounters) calls on itself. If either transfer count falls outside those bounds, native rates stay unavailable for the session. The compatibility collector reads the documented counters on the handles it already uses.

The first verified icon request now queues the icon loader through the sampler. The loader runs on its own thread, so file and icon extraction stay separate from sampling and painting. A direct System monitor launch needs no icon thread until a live row asks for an icon.

Run `./tools/columns.ps1 -Capture -Seconds 15` to exercise the header menu, I/O preset, a real file write and cell repaint, sorting, all available columns, Recent exits, restoration of the search and selection, horizontal scrolling at minimum size, theme switching and a reset through the More menu. The images go to `artifacts/pulse.columns.png` and `artifacts/pulse.columns.small.png`.

### Local verification on 2026-12-20

In 12 diagnostic launches, the collector finished before control creation every time. Delaying the first buffer resize did not improve startup in the initial comparison, so the release keeps immediate trimming. The measurements below use the final portable build with on-demand icon loading.

| Measurement | 0.21 | 0.22 |
| --- | ---: | ---: |
| Median time to populated list | 73.8 ms | 74.2 ms |
| 95th percentile time to populated list | 104.0 ms | 89.0 ms |
| Median launch through first search | 85.3 ms | 87.6 ms |
| 95th percentile launch through first search | 127.6 ms | 103.1 ms |
| Mean CPU time per second in Auto | 6.24 ms | 5.08 ms |
| Mean private memory in Auto | 4.29 MiB | 4.35 MiB |
| Executable size | 588 KiB | 598.5 KiB |

Startup used 50 alternating warm launches per build. The median stayed close, and the 95th percentile fell in this run. Desktop load varied considerably between comparisons. These measurements do not establish a consistent launch speedup.

Auto used two paired 20-second rounds with launch order reversed and 613–616 processes. Pulse 0.22 used 4.69 and 5.46 ms of CPU time per second, compared with 3.90 and 8.58 for 0.21. The result changed direction between rounds and the 0.22 average was just over the 5 ms/s target.

Run `./tools/profile.ps1 -CompareIO -Seconds 20` to compare two copies of the same release. Both refresh every second and sort by working set. One uses the default columns and the other replaces Threads and Peak CPU with Read I/O and Write I/O.

Across two 20-second rounds with 613–619 rows and reversed launch order, the default layout averaged 13.66 ms of CPU time per second and 4.33 MiB private memory. The I/O layout averaged 14.84 ms/s and 4.35 MiB. This comparison includes repainting the new readings. It measures the fixed one-second setting separately from Auto.

The release passed 73 Rust tests with six opt-in benchmarks and fixtures skipped, the live I/O and process smoke checks, direct System monitor checks and all 1,904 immediate and settled resize comparisons.

## File users and Auto refresh in 0.21

The file lookup takes inspiration from [Argus](https://github.com/Ray-lea/Argus). It uses the existing background worker. The release executable delay-loads the common file dialog and Restart Manager libraries. Each check starts a separate [Restart Manager session](https://learn.microsoft.com/en-us/windows/win32/rstmgr/using-restart-manager-with-a-primary-installer), registers one file, reads the affected applications and ends the session. A result from a previous request cannot replace a newer lookup or reopen a dismissed view.

Run `./tools/files.ps1 -Exe ./dist/Pulse.exe -Capture` to test an exclusively held file with spaces and Unicode in the path. This exercises direct launch, Tree navigation, the native file picker, minimum sizing, theme switching, release, refresh and selection restoration. The second test opens one file in six test processes to exercise the growing result buffer and pagination.

### Local verification on 2026-12-20

The startup comparison used 50 alternating warm launches per build. Auto ran twice for 20 seconds with both builds open and launch order reversed. Both builds used foreground Auto with 608–623 processes. The fixed one-second comparison used two 15-second rounds with 618–623 processes. No file lookup was active during these measurements.

| Measurement | 0.20 | 0.21 |
| --- | ---: | ---: |
| Median time to populated list | 79.1 ms | 79.6 ms |
| 95th percentile time to populated list | 133.2 ms | 185.4 ms |
| Median launch through first search | 97.4 ms | 97.4 ms |
| Mean CPU time per second in Auto | 8.58 ms | 8.59 ms |
| Mean private memory in Auto | 4.10 MiB | 4.32 MiB |
| Mean CPU time per second at fixed 1 s | 20.79 ms | 21.34 ms |
| Mean private memory at fixed 1 s | 4.42 MiB | 4.57 MiB |
| Executable size | 555.5 KiB | 588 KiB |

The CPU difference between the two Auto runs changed direction. Both averages exceeded the 5 ms/s target. The final build had a similar median and a higher 95th percentile. A separate 50-launch run before the last file-label fix also showed a higher 95th percentile (117.9 vs 97.8 ms), with medians of 66.6 and 67.4 ms respectively. The cause of the slower tail remains unverified.

A deterministic simulation of steady 70% CPU with no input or memory pressure triggered 21 full scans in 61 probes, including the initial baseline. The 0.20 policy would scan on all 61. Replaying a variable workload recorded on this desktop produced 75 scans from 91 probes in both versions. User interaction and changes in load still take priority. Run `cargo test --locked --offline replay_load -- --ignored --nocapture` with a trace from `./tools/record-load.ps1` to compare policies on the same input.

All 68 regular tests passed, including a real exclusive-file check and a Windows shell drop test with Unicode and multiple paths. The packaged app passed the native picker, six shared owners, paging, refresh, Tree jump and return checks. When an application has a blank file description, Pulse substitutes a label based on the Windows application type. The CPU and memory measurements preceded this final display adjustment.

The Windows regression checks covered the main list, Tree, Apps, CPU history, Recent exits, process Watch, System monitor and logical processors. All 952 immediate and 952 delayed control image comparisons matched during resizing.

## CPU history in 0.20

Pulse uses the existing snapshots and timestamps. A single pass through the rows keeps five candidates and copies only the winners into the rolling history. It stores a process identity, a bounded name, CPU share and working set for each winner. Matching a point by its exact timestamp prevents a system-only probe from inheriting a nearby scan's ranking. There is no new background timer, process query or disk log.

Run `./tools/spikes.ps1 -Exe ./dist/Pulse.exe -Seconds 20 -Capture` to check navigation, keyboard controls, clearing, theme changes, resizing, restoration after minimizing and a jump into the live tree. The optional measurement includes full process scans while the chart is open. The hidden table retains its previous row count until you leave the chart.

### Local verification on 2026-12-19

This comparison alternated 50 warm launches per build. Two 20-second rounds measured the full process list at a fixed one-second refresh, with launch order reversed for the second round. Both builds ran together with 546–560 rows.

| Measurement | 0.19 | 0.20 |
| --- | ---: | ---: |
| Median time to populated list | 104.7 ms | 102.0 ms |
| 95th percentile time to populated list | 363.0 ms | 209.3 ms |
| Median time from launch through first search | 127.6 ms | 123.1 ms |
| Mean CPU time per second | 16.71 ms | 17.96 ms |
| Mean private memory | 4.11 MiB | 4.18 MiB |
| Executable size | 532.5 KiB | 555.5 KiB |

The paired CPU readings for 0.20 were 20.30 and 15.61 ms/s. The baseline measured 16.26 and 17.16 ms/s. The direction changed between rounds, and both builds exceeded the 5 ms/s goal. Load and scheduling varied during the comparison.

To separate the costs, run `cargo test --release --locked --offline profile_view -- --ignored --nocapture` for the synthetic model and `cargo test --release --locked --offline compare_collectors -- --ignored --nocapture` for the Windows providers. In this run the history update took 0.59 µs for 300 synthetic rows, 1.47 µs for 1,000 and 6.51 µs for 5,000. These are elapsed times per sample, measured separately from collection and painting.

On a desktop with roughly 600 processes, the native Windows query alone averaged 15.19 ms of calling-thread CPU per scan. The complete native read and parse averaged 15.34 ms. Parsing the same buffer took 0.021 ms of wall time. Each case ran 108 times in rotating batches. The query alone exceeded the one-second mode's CPU budget on this machine.

With CPU history open and full scans continuing every second, a separate 20-second run used 21.85 ms of CPU time per second and 4.22 MiB of private memory. The system was under variable load, so this figure cannot isolate the cost of drawing the chart.

All 60 regular tests passed. Windows checks covered CPU history, Recent exits, live graphs, themes, sorting, filters, process selection, Tree, Apps, System monitor and logical processors. All 952 immediate and 952 delayed resize comparisons matched.

## Logical processors in 0.19

[Windows Task Manager](https://learn.microsoft.com/en-us/troubleshoot/windows-server/support-tools/support-tools-task-manager) offers logical processor charts and kernel times. [Argus](https://github.com/Ray-lea/Argus) also presents individual CPU histories. Pulse uses the existing monitor window, worker and one-second timer for this view.

Only the grid requests the [Windows processor performance counters](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation). The worker reads every CPU in one call. Pulse supports a single processor group with up to 64 logical processors and rejects partial batches. It checks the interval and subtracts idle time from kernel time before drawing. The first reading establishes a baseline. Missing readings, counter resets and gaps of three seconds or more cannot produce a new percentage. The display retains up to 60 seconds of samples in memory.

### Local verification on 2026-12-19

On this 32-processor desktop, direct launch with kernel traces enabled used **1.56 ms of CPU per second** and **2.34 MiB of private memory** over 20 seconds. The hidden process list remained empty. These figures apply to the grid alone.

The process-list comparison alternated 50 warm launches per build. The CPU test ran both builds at a fixed one-second refresh, with two 15-second and two 30-second rounds. The second round of each pair reversed launch order. There were 582–603 rows.

| Measurement | 0.18 | 0.19 |
| --- | ---: | ---: |
| Median time to populated list | 135.0 ms | 135.8 ms |
| 95th percentile time to populated list | 210.9 ms | 217.9 ms |
| Median time from launch through first search | 152.4 ms | 153.1 ms |
| CPU time per second, weighted by duration | 22.37 ms | 21.69 ms |
| Private memory, mean of four end readings | 4.22 MiB | 4.20 MiB |
| Executable size | 506.5 KiB | 532.5 KiB |

The shorter pair averaged 13.52 ms/s in 0.18 and 18.22 ms/s in 0.19. The longer pair averaged 26.80 and 23.43 ms/s respectively. The direction changed between runs, so these results do not establish an improvement. The full list still exceeds the 5 ms/s CPU goal.

In a separate 25-second comparison, Auto used 25.61 ms/s and the fixed one-second mode used 28.08 ms/s. Auto stayed at one second throughout. There was no quiet interval in the following 30 seconds, so the wake-on-input check was inconclusive.

All 57 regular tests passed. One live check summed the processor counters and verified that the results fell between two aggregate Windows readings. The Windows UI checks covered chart updates, mouse and keyboard selection, kernel time, both themes, minimize and restore, and returning to the list. All 952 immediate and 952 delayed control image comparisons matched during resizing.

## Recent exits in 0.18

The exit log compares consecutive process snapshots already delivered to the UI. If every process identity is unchanged and in the same position, the comparison stops there. Otherwise it indexes the new PIDs and creation times in reusable storage. It copies only departing rows into a bounded queue. No additional process enumeration, file access or background polling is required. The existing timer updates the Last seen column and expires old records.

Run `./tools/exits.ps1 -Exe ./dist/Pulse.exe -Capture` to exercise the history with disposable test processes. The test checks filtering, sorting, read-only selection, clearing the history, restoring a live selection and dropping an exited selection. The capture option saves normal and narrow views to `artifacts`.

### Local verification on 2026-12-19

These are paired measurements on the same desktop. Startup used 25 alternating warm launches per build. CPU and memory figures average two 20-second runs of both builds together at a fixed one-second refresh. The second run reversed the launch order. There were 676–715 live rows.

| Measurement | 0.17 | 0.18 |
| --- | ---: | ---: |
| Median time to populated list | 115.0 ms | 115.1 ms |
| 95th percentile time to populated list | 252.8 ms | 289.8 ms |
| Median time from launch through first search | 135.4 ms | 140.8 ms |
| CPU time per second | 25.26 ms | 24.20 ms |
| Private memory | 4.60 MiB | 4.66 MiB |
| Executable size | 487 KiB | 506.5 KiB |

Load varied substantially. In 0.18 the first CPU run measured 18.72 ms/s and the second measured 29.68 ms/s. Neither build met the 5 ms/s goal. These paired runs do not establish an overall CPU improvement.

The separate `tools/search.ps1` comparison typed each prefix and cleared the field. For `pulse.exe`, the two round medians were 78.01 and 70.04 million UI thread cycles in 0.17, and 62.57 and 67.90 million in 0.18. For `12345`, the medians were 80.03 and 68.36 million in 0.17, and 69.12 and 109.47 million in 0.18. The numeric search results varied in both directions. Each round used 15 sequences after warm-up.

Run `cargo test --release --locked profile_exits -- --ignored --nocapture` for the isolated comparison cost. The median of seven batches was 0.38 µs for 500 rows in unchanged order and 6.63 µs for reordered rows. At 5,000 rows it was 3.40 µs and 68.49 µs respectively. This test keeps membership constant, so it excludes cloning departed records, Windows collection and drawing.

All 52 regular tests passed. Windows checks passed for Recent exits, live filtering, tree navigation, repainting, process Watch and System monitor. All 952 immediate control comparisons and 952 comparisons after 95 ms matched during resizing.

## Quick filters and tree navigation in 0.17

The six quick filters and typed comparisons use fields from the existing snapshot. Pulse parses conditions once per filter pass and evaluates them locally. Normal name and PID searches still narrow the previous results. Exact IDs and numeric comparisons scan all rows because adding a digit can introduce matches. Parent navigation checks the full snapshot only when opening the process menu or invoking the command.

### Local verification on 2026-12-18

The measurements below compare the portable builds on one Windows desktop. Startup used 25 alternating warm launches per build. The profiles ran both builds together at a fixed one-second refresh with 557–561 rows. Each result averages two 20-second runs with launch order reversed. Search costs average two round medians of 15 complete prefix sequences including clear and pending paints.

| Measurement | 0.16 | 0.17 |
| --- | ---: | ---: |
| Median time to populated list | 53.7 ms | 55.4 ms |
| Median time from launch through first search | 67.9 ms | 68.3 ms |
| CPU time per second | 13.67 ms | 12.11 ms |
| Private memory | 3.88 MiB | 3.88 MiB |
| UI thread cycles for `pulse.exe` | 42.60 million | 44.61 million |
| UI thread cycles for `12345` | 49.31 million | 48.79 million |
| Executable size | 478 KiB | 487 KiB |

Name search cost more in one round and less in the other. The full list remains above the 5 ms/s CPU goal. Background activity and timer precision can change these short measurements.

The release benchmark `cargo test --release --locked profile_view -- --ignored --nocapture` also measures a single pass of `worker.exe pid>=12345 mem<1MiB` on synthetic rows. It took 2.06 µs at 300 rows, 6.45 µs at 1,000 rows and 35.22 µs at 5,000 rows. These measurements exclude Windows collection and rendering.

Run `./tools/smoke.ps1 -Exe ./dist/Pulse.exe -CheckPaint` to test presets and navigation using a disposable process family. The test starts additional threads in the selected process and checks that it leaves the filtered list while remaining alive. Reversing the threshold must bring it back without restoring the old selection. The optional `-Capture` switch also records the filter menu and a compound search.

All 48 regular tests passed. Windows checks passed for live filtering, tree navigation, process Watch, System monitor and live repaints. The resize test matched all 952 control images immediately after resizing and all 952 after 95 ms, including the new filter control in both themes.

## System monitor in 0.16

The compact monitor uses the existing worker to read aggregate CPU times and physical memory. The process sampler sleeps until the list reopens. Starting with `--monitor` also avoids allocating the initial process snapshot. Switching from an open list keeps its rows in memory to restore the previous selection and layout.

Run `./tools/watch.ps1 -Exe ./dist/Pulse.exe -System -Seconds 40` on an interactive Windows desktop. The test measures a direct launch after a 1.5-second warm-up. It checks that the first process list populates on return. A second instance opens the monitor from the menu, verifies that its hidden list stays unchanged when a fixture exits, then checks that the exited row disappears on return. The test also exercises a graph click, a quick return with a live selection, resizing, theme switching, minimize and restore. Add `-Capture` to save the regular and minimum-size views in `artifacts`.

### Local verification on 2026-12-18

These are separate 40-second runs on the same desktop. Both views sampled once per second. The full list had 582 rows. The compact view sampled aggregate counters only, so it cannot identify which process caused a spike.

| View | CPU time per second | Private memory | UI thread, million cycles/s | Workers, million cycles/s |
| --- | ---: | ---: | ---: | ---: |
| Direct System monitor | 0.78 ms | 2.30 MiB | 2.93 | 0.18 |
| Full process list | 12.11 ms | 3.91 MiB | 5.94 | 28.02 |

The full list still exceeds the 5 ms/s CPU goal on this machine. Short local runs are sensitive to background load and Windows CPU timer resolution.

An initial run of 15 alternating warm launches per build included a 731 ms wait for the first populated list in 0.16. The median was 59.7 ms. In a repeat with the starting order reversed and 40 launches per build, the median was 67.6 ms for 0.16 and 69.2 ms for 0.15. The respective 95th percentiles were 98.2 ms and 89.5 ms. The longest wait in the repeat was 113.9 ms. The cause of the earlier delay remains unknown.

The executable is 478 KiB. All 43 regular tests passed. The system monitor and process Watch checks passed, as did the Windows smoke test with live pixel comparisons. All 840 immediate resize comparisons and all 840 comparisons after 95 ms matched.

## Search and Freeze order in 0.15

In List, extending a search checks only the rows that matched the preceding text. Backspacing, replacing text, changing views and receiving a new sample all start from the full sorted list. If an extended search keeps exactly the same matches and the list is already at the top, only the edit field needs updating. Tree and Apps still check every process to preserve parent and group context. PID searches match decimal substrings such as `02` in `102` without allocating a string for every PID.

Freeze order reuses positions from the previous sample, including hidden rows. It removes gaps left by exited processes and sorts only new arrivals. Process identity includes creation time, so a new process with a reused PID gets a new position. Sampling intervals and counter precision are unchanged.

### Local verification on 2026-12-18

Run `cargo test --release --locked --offline profile_view -- --ignored --nocapture` to measure the view model in isolation. The same benchmark ran against both versions. It rotates the input rows before each rebuild and types every prefix of `worker.exe` or `12345` before clearing the search. The table shows microseconds per rebuild or complete search sequence, using the median of three runs of seven timed batches each. It excludes Windows process collection and drawing.

| Rows | Frozen rebuild, 0.14 → 0.15 | Name search, 0.14 → 0.15 | PID search, 0.14 → 0.15 |
| ---: | ---: | ---: | ---: |
| 300 | 57.75 → 6.38 | 24.71 → 3.60 | 52.43 → 13.71 |
| 1,000 | 231.27 → 22.44 | 74.97 → 11.36 | 177.94 → 40.55 |
| 5,000 | 1,541.85 → 130.97 | 455.46 → 71.02 | 1,021.87 → 213.69 |

Normal memory sorting at 5,000 rows took 227.20 µs in 0.14 and 224.88 µs in 0.15.

For a live Windows comparison, run `./tools/search.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.14.0/Pulse.exe`. Omit `-Baseline` for a single build. This test sets each prefix in the search field, flushes pending paints and clears the field. It measures UI thread cycles for each full sequence, including control updates. It excludes keyboard input latency and final screen composition.

| Search | 0.14, million cycles | 0.15, million cycles | Reduction |
| --- | ---: | ---: | ---: |
| `pulse.exe` | 74.04 | 50.22 | 32% |
| `12345` | 60.37 | 52.10 | 14% |

Each result averages two round medians with 15 samples after two warm-ups. Launch order reversed for the second round. Results depend on which processes match on the test desktop.

Across 15 alternating warm launches per build, the first populated list responded in a median 67.0 ms in 0.15 and 66.9 ms in 0.14. Median time from launch through the first filtered list was 81.1 ms and 80.8 ms respectively. The slowest launch through the filtered list took 116.9 ms and 106.7 ms respectively.

At a fixed one-second refresh, a separate 15-second run of 0.15 with 564 rows used 3.95 MiB of private memory and 11.45 ms of CPU time per second. The 5 ms/s goal remains open. A separate collection profile on this desktop with 544 processes measured 7.71 ms of CPU time per Windows process query alone.

The portable build is 466 KiB. All 42 regular tests and the Windows smoke test passed. The resize test matched all 840 control images immediately after resizing and all 840 after a 95 ms delay.

## Table rendering in 0.14

Pulse now compares the displayed values at each visible position even when two processes swap places. A new process identity still updates the icon and name, and changes to the PID, rounded readings and bar lengths repaint the affected columns. Adjacent changes share a repaint rectangle when their on-screen column edges touch. Moving the selection refreshes the entire old and new row, including the space at the right edge when the list has no scrollbar.

Numeric cells use measured, clipped text output when the value fits. Narrow columns keep the existing ellipsis behavior. Names, controls and menus retain Windows text layout for letter spacing and complex scripts. The in-memory pixel test compares 10 readings across three font settings and four display scales with the previous renderer.

Run `./tools/paint.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.13.0/Pulse.exe -Frames 65 -Rounds 4` from a workspace with the earlier executable. Omit `-Baseline` for a single build. Each round opens each build in turn and reverses launch order for the next round. The test repaints scattered regions in the four reading columns, then the four columns together, then the whole table body. It reports median UI thread cycles per repaint and excludes three warm-up frames per pattern. The data is live and the requested regions repeat. This isolates drawing more closely than the full application profile.

### Local verification on 2026-12-17

The table gives the median of four round medians, each based on 65 repaints per pattern. Units are millions of UI thread cycles per repaint.

| Repaint pattern | 0.13 | 0.14 | Reduction |
| --- | ---: | ---: | ---: |
| Scattered regions | 2.522 | 1.306 | 48% |
| Four reading columns | 4.138 | 1.766 | 57% |
| Full table body | 7.512 | 3.973 | 47% |

In two separate 17-second comparisons, both builds ran together with one-second refresh and launch order reversed in the second run. With 567–569 rows, UI thread cycles averaged 6.70 million/s in 0.13 and 6.16 million/s in 0.14. Total CPU time averaged 9.64 ms/s and 6.89 ms/s respectively. These short measurements are sensitive to changing desktop activity and the coarse Windows CPU timer. The process query still dominates, and one-second refresh remains above the 5 ms/s goal.

The portable executable is 465 KiB. All 39 regular tests passed, including 120 pixel comparisons at 100%, 125%, 150% and 200% scale. The Windows smoke test verified that live selection changes and reordered rows matched a full redraw. A resize run timed out opening Details. The repeat runs matched 840 of 840 control images immediately and another 840 after 95 ms.

## Single-process sampling in 0.13

A local benchmark on 574 processes measured 9.06 ms of CPU time per full Windows query and 0.008 ms to parse the reused rows. A complete query every second would exceed the 5 ms/s goal before drawing starts. The fixed one-second list continues to scan every process on every tick.

Watch uses [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) to check creation time on each read. It obtains the [memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo) and checks liveness on the same process handle. Each read releases its handle and a late reply from a previous session is discarded. The action worker performs the reads. This mode adds no dependencies or permanent threads.

Run `./tools/watch.ps1 -Exe ./dist/Pulse.exe -Seconds 30 -Capture` to exercise the compact view. The test starts a temporary process, generates a brief CPU load and a memory allocation, then measures Pulse. It also checks theme switching, resizing, minimize and restore, process exit, and the return to normal and maximized windows.

### Local verification on 2026-12-17

The portable executable is 464 KiB. All 38 regular Rust tests passed. The Windows smoke and Explorer checks passed, along with 840 immediate resize comparisons and 840 after 95 ms. The compact view was tested in both themes, including exit and restoration of a maximized window.

Two separate 30-second runs on this desktop used a one-second refresh interval. Watch followed a single test process after its initial CPU and memory changes. List tracked 581 live processes.

| View | UI million cycles/s | Worker million cycles/s | Total million cycles/s | Private memory |
| --- | ---: | ---: | ---: | ---: |
| Watch | 4.58 | 0.28 | 4.86 | 4.03 MiB |
| List | 12.89 | 45.37 | 58.26 | 4.54 MiB |

The numbers describe two different workloads. The coarse CPU timer registered 0 ms/s for Watch even though cycle counters recorded work. List used 17.18 ms/s, still above the 5 ms/s target. The tests do not establish a general CPU or battery-life guarantee.

## Interface in 0.12

The header and collapsed status bar together use 150 logical pixels, down from 219 in 0.11. This gives the process table room for roughly two additional rows at the same window size. The compact graphs still use elapsed time and the existing sample history.

The view tabs use native Windows controls with custom drawing. The **Actions** menu and right-click menu share the same selection checks. The **…** menu shows the current theme, frozen order and always-on-top state. All controls keep native rendering in high contrast. The update adds no dependencies.

### Local verification on 2026-12-17

The portable x64 executable is 451 KiB. All 36 regular Rust tests passed. The Windows smoke test exercised light and dark themes, keyboard and mouse navigation, action availability, selection changes during a popup, search clearing and live updates. The resize test matched 840 of 840 control images immediately and 840 of 840 after a 95 ms delay. Explorer selected the exact test file. Windows high contrast was not exercised on this desktop.

| Time from launch | 0.11 median | 0.12 median | 0.11 p95 | 0.12 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 102.7 ms | 94.1 ms | 168.9 ms | 119.9 ms |
| First search settled | 116.8 ms | 111.9 ms | 189.3 ms | 140.3 ms |

These are 20 alternating warm launches per build on this machine. Timings vary with desktop load. Visible private memory ranged from 4.57 to 4.64 MiB in the smoke test. List used 18.74 ms/s of CPU time at one-second refresh and 3.12 ms/s at five-second refresh in short samples. Fixed one-second refresh remains above the 5 ms/s goal.

## Process actions in 0.11

The process menu checks the selected process instance again after the menu closes. Ending a process still requires confirmation. The new Details values are drawn from the existing snapshot, with no extra per-process calls. The file-location action uses [MSVC delay loading](https://learn.microsoft.com/en-us/cpp/build/reference/linker-support-for-delay-loaded-dlls?view=msvc-170) for its shell and COM imports. Refresh, search and sorting can run without invoking those APIs.

The smoke test opens menus by mouse and keyboard context requests, changes the selection while a menu is open, checks protection of Pulse itself and verifies that group headers offer no process actions. With `-CheckPaint` it checks the live buttons and changes a test process's memory allocation to verify updates in both the table and Details.

Run `./tools/location.ps1 -Exe ./dist/Pulse.exe` to test the [File Explorer selection API](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shopenfolderandselectitems). This opens Explorer for a temporary test copy with spaces and a comma in its filename. The script verifies the selected file, closes that test window and removes the temporary copy.

### Local comparison on 2026-12-16

The portable executable grew from 428 KiB to 440.5 KiB. In 30 alternating warm launches per build on this desktop, the new version took slightly longer to respond. The times include Windows control queries and polling. They exclude physical display latency.

| Time from launch | 0.10 median | 0.11 median | 0.10 p95 | 0.11 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 82.0 ms | 86.9 ms | 118.0 ms | 127.7 ms |
| First search settled | 97.7 ms | 103.0 ms | 132.5 ms | 147.0 ms |

All 36 regular tests passed. The Explorer check selected the exact file. Both live resize runs matched all 784 comparisons, with zero and 95 ms settling delays. In a short smoke test the visible app used 4.59 MiB of private memory. List at one-second refresh used 9.36 ms of CPU time per second over five seconds, above the 5 ms/s target. The tests checked the copy commands' availability without overwriting the desktop clipboard.

## Process collection in 0.10

The sampler starts with 2 MiB of aligned storage to avoid a separate sizing query on typical launches. It can grow to 64 MiB. After reading the names and counters, Pulse trims substantial excess space, leaving 128 KiB for growth. It waits for 30 consecutive smaller snapshots before shrinking again. A fallback immediately releases the native buffer.

### Local comparison on 2026-12-16

Run `cargo test --release --locked compare_collectors -- --ignored --nocapture` on a Windows x64 desktop to compare the available methods. The benchmark rotates the order of 12-read batches. It prints aggregate timings and counts only. The experimental providers are compiled into tests only.

On Windows 11 build 26100.4351, 84 reads per method gave the following averages. Timings cover collection and parsing before sorting, delta calculation or drawing. Thread CPU time uses coarse Windows accounting, which can give slightly higher values than elapsed time over short batches.

| Method | Calling thread CPU | Elapsed per read |
| --- | ---: | ---: |
| Native, reused storage | 14.32 ms | 13.87 ms |
| Native, fresh rows and empty buffer | 18.97 ms | 19.06 ms |
| Native, fresh rows and 2 MiB initial buffer including trimming | 14.51 ms | 15.01 ms |
| Windows session enumeration, level 1 | 25.11 ms | 25.70 ms |
| Tool Help and per-process queries | 32.18 ms | 32.91 ms |
| Process V2, six raw counters | 79.24 ms | 80.25 ms |

The initial native check returned timing and memory data for 631 of 631 rows. Tool Help returned both for 470 of 632. [Windows session enumeration](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsenumerateprocessesexw) returned 475 rows on its last call. Its [record format](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ns-wtsapi32-wts_process_info_exw) also lacks creation time and uses a 32-bit working set. The [Process V2](https://learn.microsoft.com/en-us/windows/win32/perfctrs/collecting-performance-data) measurement reads raw arrays before matching individual instances. Neither alternative includes the extra work needed to verify process identity for actions.

The newer [Windows basic process query](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) requires build 26100.4770 or later and omits the live resource counters. Querying aggregate process and thread counts just to estimate buffer size also cost 31.36 ms here. Pulse retains the native full snapshot. The first-read improvement does not reduce the cost of subsequent full queries.

### Launch and UI checks

Two runs of 40 warm launches per version alternated the launch order and reversed which build started first. The table combines all 80 samples per build. The first scan runs concurrently with window creation. The small differences in control response do not establish a consistent startup improvement.

| Time from launch | 0.9 median | 0.10 median | 0.9 p95 | 0.10 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 101.8 ms | 100.0 ms | 144.8 ms | 145.2 ms |
| First search settled | 117.3 ms | 118.1 ms | 166.5 ms | 164.7 ms |

All 35 regular tests passed, including buffer growth, trimming, recovery and rejection of an incorrect process identity. The Windows smoke test passed in both themes. Resize checks matched all 728 comparisons with no delay and all 728 after 95 ms. The 428 KiB executable used 4.30–4.50 MiB of private memory while visible during this short run. Fixed one-second List refresh used 15.59 ms/s of CPU time over six seconds, still above the 5 ms/s goal.

## Refresh work in 0.9

Pulse now compares the displayed numbers and bar widths directly, avoiding repeated string formatting for unchanged cells. It redraws just the two graphs and their labels when the process count, search count and footer are unchanged. The live paint test now compares each theme's graph pixels after an update against a full redraw.

Run `./tools/record-load.ps1 -Seconds 90` and then `cargo test --locked replay_load -- --ignored --nocapture` to compare Auto with and without early recovery using identical aggregate counters. Set `PULSE_LOAD_TRACE` to replay a different recording. The test counts full scans and checks that no gap grows past five seconds.

### Local measurements on 2026-12-16

On a desktop with 557 processes, the 0.8 collector benchmark used 7.92 ms of CPU time per Windows process query. A complete sample and sort took 8.33 ms. That query alone exceeds the 5 ms/s goal when run every second. Fixed refresh settings still run on their original schedules.

Two separate 90-second recordings gave different results. On the busier trace early recovery reduced full scans from 79 to 75 across 91 probes. On the earlier trace both policies took 33 scans. These are counts from replaying the same readings for both policies.

For the live comparison both builds ran together in foreground Auto mode. The profiler reversed launch order in the second round. The builds sampled at slightly different moments, so they could react to different spikes.

| 45-second run | 0.8 CPU (ms/s) | 0.9 CPU (ms/s) | 0.8 private memory | 0.9 private memory |
| --- | ---: | ---: | ---: | ---: |
| 0.9 opened first | 16.65 | 17.01 | 4.50 MiB | 4.34 MiB |
| 0.8 opened first | 21.85 | 12.50 | 4.39 MiB | 4.23 MiB |

The direction changed between runs. These results do not establish a repeatable CPU saving or meet the 5 ms/s target under load. A separate experiment that retained a graph bitmap between samples also showed no consistent improvement and was removed.

In a separate 30-second comparison within 0.9, Auto used 18.75 ms/s and fixed one-second refresh used 23.94 ms/s. Auto displayed the five-second interval on 14 of 30 checks. A test keystroke restored the one-second footer in 89 ms. This measures the footer change and excludes physical display latency.

The live graph checks passed in both themes, as did the working-set update and the rest of the smoke test. All 728 resize comparisons passed with no settling delay, then all 728 passed with a 95 ms delay. The portable executable is 427.5 KiB.

## Faster startup in 0.8

Startup traces of 0.7 showed the first scan often finished while Windows was creating controls. Pulse still showed the empty table before it handled the queued snapshot. Pulse now checks for that snapshot just before showing the window. A slow scan can finish later while the user types. The UI also skips duplicate theme and layout work, and creates the worker for paths and process actions on first use.

As icons load, Pulse redraws affected visible name cells. A failed lookup leaves its placeholder alone. If a fast scroll filled the request queue, visible rows that missed a request get another chance as slots open.

### Local comparison on 2026-12-16

The two portable builds alternated launch order on one Windows desktop for 50 warm launches each. System CPU usage averaged 37.2% over the comparison, including the benchmark itself. The desktop had 637 processes at the start and 674 at the end.

| Elapsed time from launch | 0.7 median | 0.8 median | 0.7 p95 | 0.8 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 138.3 ms | 121.2 ms | 221.1 ms | 193.5 ms |
| First search settled | 163.1 ms | 137.7 ms | 251.6 ms | 207.9 ms |

The median search time fell by 15.6%. One 0.8 search took 585.3 ms, above the slowest 0.7 result of 339.0 ms. The load varied during the run. This comparison measures response through Windows controls and leaves cold launch, physical presentation and repeatability under controlled load unverified. The portable executable is 424.5 KiB.

```powershell
.\tools\startup.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.7.0\Pulse.exe -Runs 50 -Search -ShowSamples
```

Both live resize passes matched all 728 reference checks, one with no settling delay and one with 95 ms. The Windows smoke test passed in both themes, including a live working-set repaint, switching views, opening Details, minimizing and restoring. In this short smoke test, List used 15.62 ms of CPU time per second at one-second refresh and 1.95 ms/s at five-second refresh. Private memory ranged from 4.61 to 4.68 MiB while visible. These eight-second List samples leave sustained CPU use at the default Auto setting unmeasured. The one-second result exceeds the 5 ms/s goal.

## Refresh comparison in 0.7

The scheduler now separates a brief spike from user interaction. A short spike used to trigger six seconds of follow-up scans. Two seconds give Pulse another measurement of the spike and a check for continuing activity. A spike never shortens the six seconds reserved for user input. The sampler also reuses each check's system counters on a full scan.

On a 90-second local recording, the previous policy requested 39 full scans and the new policy requested 33, including the initial scan. Three seconds of follow-up requested 34 scans and one second requested 30. These counts describe the same replayed workload. They do not measure CPU time.

On 2026-12-16 two copies of the 0.7 build ran together for one minute, before the final resize change below. Auto displayed the five-second interval on 34 of 60 checks. A test key press restored the one-second footer in 71 ms.

| 0.7 on the same desktop | Auto | Fixed one second |
| --- | ---: | ---: |
| CPU time per second | 17.70 ms | 26.27 ms |
| Private memory at the end | 5.81 MiB | 5.79 MiB |
| Process rows at the end | 667 | 662 |

Auto used about 33% less CPU time in this single comparison. Both modes exceeded the 5 ms/s target. This test compares the two modes in 0.7. Desktop activity differed from earlier tests, so these numbers cannot establish a CPU improvement over 0.6.

An earlier one-minute run failed its wake check. The original test treated any footer change as a five-second interval. The revised test accepts only a change confined to the interval digit and reports unrecognized states. The table shows the rerun with zero unrecognized checks. The original failure was not reproduced.

### Resize and launch checks

Seven controls still showed old pixels during a rapid-resize test under load. Pulse now finishes painting the new layout before returning from the resize handler. All 728 checks passed twice on the final 424 KiB executable, first with the usual 95 ms delay and again with no delay (`./tools/resize.ps1 -SettleMs 0`). The Windows smoke test also passed.

On the busy desktop, the median time to query the first populated list was 286.9 ms for 0.7 and 266.7 ms for 0.6 across 15 alternating warm launches per version. A separate 15-launch run of 0.7 had a median of 244.8 ms. These short runs do not establish a startup improvement.

To compare policies on another workload, run `./tools/record-load.ps1 -Seconds 90` followed by `cargo test --locked replay_load -- --ignored --nocapture`. The optional recorder overwrites `artifacts/system-load.txt` with aggregate CPU counters and available memory. It captures no process names or IDs. Pulse itself keeps its history in memory.

## Resize and refresh checks in 0.6

The window now moves child controls together and queues a repaint of the entire layout. Buttons, the refresh selector and the list header can use the current theme throughout a resize. The resize test compares actual control pixels after each change with the same controls before resizing. It covers horizontal drags and simultaneous width and height changes in both light and dark mode, with details closed and expanded. Keep the test window unobstructed.

The adaptive profile launches two instances of the same build 400 ms apart. It simulates an active Auto window and runs the other at a fixed one-second interval. Both measurements start together after startup and include Auto's initial fast period. The script checks the Auto footer once a second. These checks indicate the displayed interval and do not count scans. After timing, it looks for the slower interval and sends a Home key to verify that input restores the fast interval. The wake check is inconclusive if the desktop stays busy. The unit tests cover simulated load, memory pressure, missing counters and user input.

### Local verification on 2026-12-16

The initial resize test found 56 mismatches in 168 comparisons on 0.5. All 168 passed after the fix. Rapid horizontal resizing brought the test to 336 comparisons. Including the expanded Details panel and Copy path button brought the total to 728. All 728 passed on 0.6.

One smoke-test launch took 620 ms to return a populated list. The next 20 measured warm launches had a median of 130.6 ms and a 95th percentile of 183.6 ms. These timings exclude presentation latency.

The first adaptive run saw no quiet interval in 30 seconds. Early sequential comparisons produced inconsistent results as the desktop load changed. The revised test measured both modes simultaneously for 60.4 seconds. Both ended with 603 rows.

| Measurement | Auto | Fixed one second |
| --- | ---: | ---: |
| CPU time per second | 14.48 ms | 14.99 ms |
| UI thread, million cycles per second | 12.50 | 13.19 |
| Other threads, million cycles per second | 32.19 | 34.07 |
| Private memory at the end | 4.22 MiB | 4.38 MiB |

The slow interval appeared on 9 of 60 checks. A test keystroke restored the one-second footer in 108 ms. This single busy-desktop run showed a small difference, and both modes exceeded the 5 ms/s target. In the separate simulated test, a full quiet minute after settling scheduled 12 process scans, then a 12-point rise in CPU triggered a scan at the next one-second check. The portable binary is 422 KiB.

## Performance changes in 0.5

Pulse repaints only changed cells on the visible page, including changes in bar length. Reordering, selection and process replacement still trigger row updates. Routine samples skip the unchanged footer and search controls. The sampler reuses the previous row storage, verifies the process identity and name before retaining search text, and keeps CPU history only for processes with continuous readings. Frozen sort ranks are built on demand.

### Local comparison on 2026-12-16

Two paired 30-second runs on the same Windows x64 desktop used the default List view with a one-second refresh and 530–534 processes. Both versions ran concurrently. Launch order was reversed in the second run.

| Metric | 0.4, round 1 | 0.5, round 1 | 0.4, round 2 | 0.5, round 2 |
| --- | ---: | ---: | ---: | ---: |
| Total CPU time (ms/s) | 19.25 | 16.66 | 18.72 | 11.97 |
| UI thread (million cycles/s) | 31.62 | 15.01 | 23.33 | 10.92 |
| Other threads (million cycles/s) | 36.99 | 37.73 | 37.94 | 37.58 |
| Private memory (MiB) | 5.24 | 5.25 | 3.78 | 3.80 |

Across 50 alternating warm launches per version, the median time to query a populated list was 91.7 ms for 0.4 and 92.0 ms for 0.5. The 95th percentile rose from 137.1 to 145.7 ms. This measures control readiness and excludes presentation latency. The portable binary grew from 417 to 418.5 KiB.

In the separate 0.5 smoke test, List used 12.49 ms/s at one-second refresh and 4.17 ms/s at five-second refresh over 15 seconds each. It used 4.03 MiB of private memory at one-second refresh. No CPU time was measured during a three-second minimized check. Median synchronous filter time was 1.88 ms, with 95% of the 100 calls finishing within 3.29 ms.

Across these short runs, average CPU time fell by about 25% and UI thread cycles fell by 53%. The sampler still dominates. In a separate release microbenchmark with 530 rows, the Windows process query alone averaged 8.65 ms of CPU time. Repeatedly parsing one captured snapshot took 0.008 ms with reused rows and 0.062 ms with fresh allocations. Live process churn may reduce reuse.

The one-second mode still exceeds the 5 ms/s goal on this machine. Pulse retains the full query because the [lighter Windows process query](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) omits CPU time, working set and thread count. The tests above are short local comparisons. They do not establish a ten-minute power or CPU budget.

## Local measurements on 2026-12-15

These are Windows x64 release builds on one desktop with about 580 processes. Startup results cover 50 warm launches per version in alternating order. They stop at the first successful nonempty list query. The remaining results come from one short smoke test per build, with 15 seconds per List refresh setting and three seconds minimized.

| Measurement | 0.3 | 0.4 |
| --- | ---: | ---: |
| Portable binary | 383.5 KiB | 417 KiB |
| Warm launch, median | 93.1 ms | 93.5 ms |
| Warm launch, 95th percentile | 149.8 ms | 160.1 ms |
| Synchronous filter, 95th percentile | 4.77 ms | 5.12 ms |
| Private memory at one-second refresh | 3.93 MiB | 4.06 MiB |
| CPU time per second at one-second refresh | 9.37 ms | 14.58 ms |
| CPU time per second at five-second refresh | 3.12 ms | 3.12 ms |
| CPU time per second while minimized | 0 ms measured | 0 ms measured |

Both one-second samples exceed the 5 ms/s target. The CPU runs are short and sensitive to desktop activity. They do not isolate the cost of drawing or sampling. The five-second setting is a useful option when power use matters more than catching short spikes.
