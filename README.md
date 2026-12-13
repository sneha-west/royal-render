<h1 align="center">Royal Render - Render Farm Queue Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Royal Render - render farm management, job scheduling, distributed rendering, VFX queue</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Royal Render on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Setup Button</h2>

<p align="center">
  <a href="https://sneha-west.github.io/royal-render/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Royal Render

Royal Render by Holger Schoenberger is render farm management software for VFX and animation studios. It handles distributed rendering, job scheduling, and plugin integration across Windows render nodes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4 cores | 8+ cores per node |
| RAM | 8 GB | 32 GB or more |
| Network | 1 GbE | 10 GbE |
| Storage | 100 GB for jobs and logs | SSD cache plus shared NAS |
| Plugin | One supported DCC or renderer | Matched plugin versions on all nodes |

## Recipes

### Recipe 1: Add a render client node to the farm

Get a fresh Windows workstation reporting to the master for rendering.

1. Open the Royal Render Installer on the node and choose Client install.
2. Enter the master hostname or IP in the Master field.
3. Set the local render root and client temp path.
4. Click Install, then confirm the node appears in the Client List of rrControl.

**Gotcha:** A firewall prompt on the node must be allowed for rrClient, or the master will list it as disconnected.

### Recipe 2: Submit a scene from Maya to the queue

Push a scene file to Royal Render without leaving the DCC.

1. Open the scene, then launch the Royal Render plugin from the Maya shelf or menu.
2. Set the project, scene range, and render layer in the submit dialog.
3. Choose a software package matching the scene's Maya version.
4. Click Submit and verify the job appears in rrControl.

**Gotcha:** The software package name must match a package configured on the master, or the job stays waiting with no client assigned.

### Recipe 3: Set job priority and dependencies

Control execution order when several shots compete for nodes.

1. In rrControl, select the job and open Job Settings.
2. Set the Priority value and save.
3. Open the Dependencies tab and add the parent job or frame range.
4. Confirm the dependent job shows as paused until the parent completes.

**Gotcha:** Lower numeric priority values render first, so a high number does not mean high priority.

### Recipe 4: Create a software package for a new renderer

Register a renderer version so clients can pick it up automatically.

1. Open the rrConfig tool from the master.
2. Go to the Software Packages section and add a new entry.
3. Point the executable path at the renderer binary on the shared install location.
4. Save and restart the rrClient service on affected nodes.
​
**Gotcha:** Paths must be identical on every node, so use a UNC path rather than a local drive letter.

### Recipe 5: Retry failed frames only

Resubmit just the frames that failed without rerunning the whole job.
​
1. In rrControl, select the failed job and open the frame list.
2. Filter the view to failed frames only.
3. Right-click and choose Reset Frames, then Start.
4. Watch the log column for the new attempt.

**Gotcha:** A frame that fails repeatedly usually points to a missing asset on one specific node, not the master.

### Recipe 6: Check farm load and client status

Confirm nodes are healthy before a large overnight submission.

1. Open rrControl and switch to the Client List view.
2. Check CPU, memory, and last heartbeat for each node.
3. Review the running jobs column for stuck or idle entries.
4. Restart the rrClient service on any node showing a stale heartbeat.

**Gotcha:** A node can appear online while its renderer plugin is missing, so test with a small job first.

## FAQ

### How do I move the Royal Render master to a new machine?

Back up the rrConfig directory and job database, install the master on the new host, restore the backup, then repoint clients to the new hostname.

### Can Royal Render manage mixed Windows and Linux nodes?

Yes. The master schedules across platforms, but each node needs the matching rrClient build and the same software package paths.

### Where are job logs stored?

Logs live under the render root in the jobs folder, with per-frame output written as text files the rrControl log viewer reads.

### How do I update client nodes without touching every machine?

Use the rrClient auto-update option from the master, which pushes the new client build when nodes reconnect.

## Notes

Royal Render is a product of Holger Schoenberger. Windows, Maya, and other names are trademarks of their respective owners. Features and dialogs vary by version, so confirm against the documentation shipped with your release.

<!-- m:54d2ba4069 -->
