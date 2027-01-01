import subprocess
from pathlib import Path

class Shell:
    def __init__(self):
        self.cwd = Path.home()

    def change_directory(self, path):
        target = Path(path).expanduser()
        if not target.is_absolute():
            target = self.cwd / target
        target = target.resolve()
        if not target.is_dir():
            raise ValueError("Directory not found")
        self.cwd = target
        return str(self.cwd)

    def execute(self, argv):
        allowed = {
            "pwd", "ls", "whoami",
            "uname", "df", "uptime"
        }

        if not argv or argv[0] not in allowed:
            raise PermissionError(
                "Command not enabled in this prototype"
            )

        result = subprocess.run(
            argv,
            cwd=self.cwd,
            capture_output=True,
            text=True,
            timeout=15
        )

        return {
            "exit_code": result.returncode,
            "stdout": result.stdout,
            "stderr": result.stderr
        }

    def git_status(self):
        result = subprocess.run(
            ["git", "status", "--short", "--branch"],
            cwd=self.cwd,
            capture_output=True,
            text=True,
            timeout=15
        )
        return result.stdout or result.stderr
