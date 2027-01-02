' Double-click after cargo build --release. No console window is shown.
Set shell = CreateObject("WScript.Shell")
Set fs = CreateObject("Scripting.FileSystemObject")
root = fs.GetParentFolderName(WScript.ScriptFullName)
exe = fs.BuildPath(root, "target\preferences\release\full-dive-windows.exe")
If Not fs.FileExists(exe) Then exe = fs.BuildPath(root, "full-dive-windows.exe")
If Not fs.FileExists(exe) Then exe = fs.BuildPath(root, "target\release\full-dive-windows.exe")
If Not fs.FileExists(exe) Then
  MsgBox "Build Full Dive Windows first: cargo build --release", 48, "Full Dive Windows"
Else
  shell.Run Chr(34) & exe & Chr(34) & " --overlay", 0, False
End If
