<h1 align="center">Leica Captivate - Field Surveying and Stakeout Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat" alt="Version 2026"></p>

<p align="center"><i>Leica Captivate - total station software, GNSS workflows, stakeout routines, as-built measurement</i></p>

<p align="center"><img src="./assets/cover.png" alt="Leica Captivate on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://kofikowalczyk82.github.io/leica-captivate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Leica Captivate

Leica Captivate is field surveying and construction software from Leica Geosystems for total station and GNSS work. It handles stakeout, as-built measurement, and data transfer between instruments and the Windows desktop.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 8 GB | 16 GB |
| GPU or network | DirectX 11 GPU | Discrete GPU, wired Ethernet |
| Storage | 20 GB free | 50 GB SSD |
| Instrument link | USB or Bluetooth connection | Leica radio handle or GSM modem |

## Recipes
​
### Recipe 1: Set up a total station job from scratch

Create a new job with the correct coordinate system before measuring anything.

1. Open the Captivate desktop app and go to **Jobs > New Job**.
2. Enter a job name, then pick the coordinate system from **Properties > Coordinate System**.
3. Set the height mode (orthometric or ellipsoidal) and confirm the point ID template.
4. Save the job and check it appears under **Jobs > Recent**.

**Gotcha:** A job created without a coordinate system will default to local coordinates and cannot be reprojected later without a transform.

### Recipe 2: Import a coordinate list for stakeout
​
Load design points from a CSV so the crew can stake them in the field.

1. Go to **Transfer > Import > ASCII/CSV**.
2. Select the file and map columns to point ID, easting, northing, and elevation.
3. Assign the target job and set the import format to your regional convention.
4. Run the import and confirm the point count in the log.
​
**Gotcha:** Decimal comma versus decimal point in the CSV is a silent failure. Check the delimiter and decimal separator before importing.

### Recipe 3: Configure a GNSS rover for RTK corrections

Pair the rover and point it at the correct correction stream.

1. Open **Connections > GNSS Rover** and select the receiver over Bluetooth.
2. Set the antenna height and antenna type in **Rover Setup**.
3. Add the RTK correction source: NTRIP caster, base radio, or network.
4. Apply the setup and verify fix status in the status bar.

**Gotcha:** Antenna height measured to the wrong reference point (slant versus vertical) offsets every fix; confirm the measurement method in the antenna profile.

### Recipe 4: Run a stakeout for a design point

Guide the instrument operator to the design point and mark it.

1. Choose **Stakeout > Stake Point** and select the point from the job.
2. Confirm the instrument is oriented and set the stakeout tolerance.
3. Follow the on-screen delta to turn and distance until within tolerance.
4. Press **Store** to record the as-staked point and continue to the next.

**Gotcha:** Returning to a staked point without clearing the previous target set can compound orientation error. Recheck backsight after every setup change.

### Recipe 5: Capture as-built measurements into the job

Record measured points and link them to the design for later comparison.

1. Open **Measure > Measure Points** and choose the point code from the code list.
2. Enter the point ID or accept the auto-increment.
3. Take the measurement and press **Store**.
4. Add a note or photo via the attribute panel if required.

**Gotcha:** Duplicate point IDs overwrite existing records when auto-increment is off. Check the ID template under job properties.

### Recipe 6: Export field data back to the office

Package the job for the CAD or GIS team on the desktop.

1. Go to **Transfer > Export > ASCII/CSV** and select the source job.
2. Choose the coordinate order, precision, and delimiter for the target system.
3. Set the output folder and filename convention.
4. Run the export and verify the file opens in the office tool.

**Gotcha:** Elevation fields can export as blank if height mode mismatches the job; confirm the vertical datum before export.

## FAQ

### Can Captivate desktop open jobs created on the field controller?

Yes, jobs are portable between the controller and the Windows desktop build, provided the coordinate system and firmware versions match.

### How do I update the coordinate system library?

The coordinate system library is updated through the Leica Geosystems update channel and can be reloaded from the desktop app under settings.

### What file formats can Captivate export for CAD?

Captivate exports ASCII, CSV, DXF, and LandXML among others, depending on the installed license and job type.

### Can I connect a total station and GNSS rover at the same time?

Captivate supports simultaneous instrument connections for combined setups, but RTK corrections and total station links use separate ports.

## Notes

Leica Captivate and Leica Geosystems are trademarks of Leica Geosystems AG. This page provides workflow guidance for licensed users; features and menu paths may differ between software versions.

<!-- m:106cb55b65 -->
