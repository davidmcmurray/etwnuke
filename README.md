# etwnuke

A short script for clearing out open Event Tracing for Windows sessions.

Some profiling tools use ETW, but it only has a limited number of slots available, and programs/services often contend for them. This script is a sledgehammer solution that simply attempts to close all open sessions - for when you just need to make space for your profiler. 
