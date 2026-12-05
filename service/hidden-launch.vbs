' hidden-launch.vbs: runs a console program WITHOUT a visible window (Windows only).
' Usage (scheduled task): wscript.exe //B //Nologo hidden-launch.vbs <program> <arg1> ...
'
' WHY: a task in an interactive session that starts node.exe directly OPENS A CONSOLE
' WINDOW on the user's desktop, at logon and at every restart. A window that steals the
' focus is a defect the user sees, and closing it kills the daemon.
'
' DO NOT REMOVE THE WAIT (third argument True) NOR THE QUIT WITH THE CHILD'S CODE:
' the task's EventTrigger restarts the daemon on a NON-ZERO result (the stale-code exit,
' 90). Without them wscript would return 0 at once and that restart would never fire.
Dim i, a, line, code
If WScript.Arguments.Count = 0 Then WScript.Quit 2
line = ""
For i = 0 To WScript.Arguments.Count - 1
  a = Replace(WScript.Arguments(i), """", "")
  If line <> "" Then line = line & " "
  line = line & """" & a & """"
Next
code = CreateObject("WScript.Shell").Run(line, 0, True)
WScript.Quit code
