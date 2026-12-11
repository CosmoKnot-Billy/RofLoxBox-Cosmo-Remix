@echo off
rem For testing the update only (not part of a release): opens RB Cosmo Remix
rem pretending to be an old version, so the top bar offers the update.
set ROFLOXBOX_UPDATE_AS=0.0
start "" "%ProgramFiles%\RB Cosmo Remix\RB Cosmo Remix.exe"
