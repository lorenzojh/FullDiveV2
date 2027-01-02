import json, os, queue, subprocess, threading, time
from pathlib import Path
from diagnostics import event, failure
from usage_tracker import enabled, status
from voice_router import ask_agent, reset
ROOT=Path(__file__).resolve().parent

def main():
    # Opt-in: headphones recommended; suppress exact echoed responses.
    speech = None
    spoken = ''
    speak = os.environ.get('FULLDIVE_SPEAK','0') == '1' 
    while True:
        if not enabled():
            status('Idle'); time.sleep(.15); continue
        reset(); status('Starting streaming speech')
        proc=subprocess.Popen([str(ROOT/'FullDiveStream.app/Contents/MacOS/FullDiveStream')],stdout=subprocess.PIPE,text=True,bufsize=1)
        commands=queue.Queue(maxsize=4); stop=threading.Event()
        def worker():
            nonlocal speech, spoken
            while not stop.is_set():
                try: text,received=commands.get(timeout=.1)
                except queue.Empty: continue
                if stop.is_set() or not enabled(): continue
                try:
                    if text.lower().strip('.!?')=='stop listening':
                        (ROOT/'overlay_state.txt').write_text('idle'); continue
                    start=time.monotonic(); response=ask_agent(text)
                    event('COMMAND_LATENCY',queue_ms=round((start-received)*1000),execution_ms=round((time.monotonic()-start)*1000))
                    if response:
                        print('FullDive:',response,flush=True)
                        if speak and enabled():
                            if speech and speech.poll() is None: speech.terminate()
                            spoken = response[:500]
                            speech = subprocess.Popen(['/usr/bin/say',spoken])
                except Exception: failure('STREAM_COMMAND_FAILED')
        thread=threading.Thread(target=worker,daemon=True); thread.start()
        def reader():
            nonlocal speech
            for line in proc.stdout:
                if stop.is_set(): break
                try: msg=json.loads(line)
                except ValueError: continue
                kind=msg.get('kind'); text=msg.get('text','')
                if kind=='ready': status('Listening'); event('STREAM_READY')
                elif kind=='partial': status('Listening: '+text[:80])
                elif kind=='final' and text and enabled():
                    if speech and speech.poll() is None:
                        if text.lower().strip('.!? ') in spoken.lower(): continue
                        speech.terminate()
                    try: commands.put_nowait((text,time.monotonic()))
                    except queue.Full: event('COMMAND_QUEUE_FULL')
                elif kind in ('error','fatal'): event('STREAM_ERROR',message=text); print(text,flush=True)
        read=threading.Thread(target=reader,daemon=True); read.start()
        try:
            while enabled() and proc.poll() is None: time.sleep(.1)
        finally:
            stop.set()
            if speech and speech.poll() is None: speech.terminate()
            if proc.poll() is None: proc.terminate()
            proc.wait(); read.join(timeout=2); thread.join()
            if enabled(): (ROOT/'overlay_state.txt').write_text('idle')
            status('Idle')
if __name__=='__main__':
    try: main()
    except KeyboardInterrupt: pass
