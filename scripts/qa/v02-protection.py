#!/usr/bin/env python3
"""Independent fixture-only protected roles and whole-plan identity preflight checks."""
import json, os, pathlib, pty, select, shutil, signal, subprocess, sys, tempfile, time
APP=pathlib.Path(sys.argv[1] if len(sys.argv)>1 else 'target/debug/sherlock').resolve()
root=pathlib.Path(tempfile.mkdtemp(prefix='wir-protection-v02-')).resolve();(root/'.git').mkdir()
children=[];results=[]
def check(name,ok,detail=''):
    results.append({'check':name,'passed':bool(ok),'detail':detail})
    if not ok:raise AssertionError(name+': '+detail)
def run(*args):return subprocess.run([str(APP),*map(str,args)],text=True,capture_output=True,timeout=20)
def data(*args):
    r=run(*args)
    if r.returncode:raise AssertionError(r.stderr)
    return json.loads(r.stdout)
def launch(argv):
    p=subprocess.Popen(argv,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True);children.append(p)
    line=p.stdout.readline()
    if not line:raise AssertionError(p.stderr.read())
    return p,json.loads(line)
try:
    c=root/'listener.c';c.write_text('''#include <stdio.h>
#include <unistd.h>
#include <sys/socket.h>
#include <netinet/in.h>
int main(void){int fd=socket(AF_INET,SOCK_STREAM,0); struct sockaddr_in a={0};a.sin_family=AF_INET;a.sin_addr.s_addr=htonl(INADDR_LOOPBACK);if(bind(fd,(struct sockaddr*)&a,sizeof(a))||listen(fd,4))return 1;socklen_t z=sizeof(a);getsockname(fd,(struct sockaddr*)&a,&z);printf("{\\"pid\\":%d,\\"port\\":%d}\\n",getpid(),ntohs(a.sin_port));fflush(stdout);for(;;)pause();}''')
    subprocess.run(['cc',str(c),'-o',str(root/'custom-server')],check=True,capture_output=True)
    for name in ('codex','postgres'):shutil.copy2(root/'custom-server',root/name)
    custom,dc=launch([str(root/'custom-server')]);agent,da=launch([str(root/'codex')]);db,dd=launch([str(root/'postgres')])
    inv=data('list','--project',root,'--group','project','--tree','--json')
    entries={p['identity']['pid']:p for p in inv['processes']};cs=inv['classifications'];sv={s['root_pid']:s for s in inv['services']}
    check('unknown compiled listener visible in default development view',custom.pid in entries and cs[str(custom.pid)]['runtime']=='unknown')
    filtered=data('list','--project',root,'--runtime','unknown','--kind','server','--json')
    check('unknown + server facet finds custom listener',custom.pid in {p['identity']['pid'] for p in filtered['processes']})
    check('own agent role and database role classified and excluded', 'agent' in cs[str(agent.pid)]['purposes'] and 'database' in cs[str(db.pid)]['purposes'] and not sv[agent.pid]['eligible'] and not sv[db.pid]['eligible'])
    preview=data('stop-project',root,'--dry-run','--json')
    check('project stop preview excludes protected agent/database listeners',{p['identity']['pid'] for p in preview['targets']}=={custom.pid},repr(preview))
    rejected=run('stop-service',agent.pid,'--yes','--json')
    check('explicit protected service bulk stop refuses without signal',rejected.returncode!=0 and agent.poll() is None,rejected.stderr)
    source=root/'exec-listener.py';source.write_text('''import os,signal,socket,sys,time,json
if 'SHERLOCK_QA_SOCKET' in os.environ:s=socket.socket(fileno=int(os.environ['SHERLOCK_QA_SOCKET']))
else:
 s=socket.socket();s.bind(('127.0.0.1',0));s.listen();s.set_inheritable(True);os.environ['SHERLOCK_QA_SOCKET']=str(s.fileno())
def change(*unused):os.execv(sys.executable,[sys.executable,__file__,'changed'])
signal.signal(signal.SIGUSR1,change)
print(json.dumps({'pid':os.getpid(),'port':s.getsockname()[1]}),flush=True)
while True:time.sleep(1)
''')
    identity,di=launch([sys.executable,str(source)])
    before=data('show',identity.pid,'--json')
    master,slave=pty.openpty();p=subprocess.Popen([str(APP),'stop-service',str(custom.pid),str(identity.pid)],stdin=slave,stdout=slave,stderr=slave);os.close(slave)
    out=b'';deadline=time.monotonic()+15
    while b'Type STOP' not in out and time.monotonic()<deadline:
        if select.select([master],[],[],.2)[0]:out+=os.read(master,65536)
    check('multiple-service review includes both exact PIDs',b'Type STOP 2' in out,out.decode(errors='replace'))
    os.kill(identity.pid,signal.SIGUSR1)
    for _ in range(30):
        after=data('show',identity.pid,'--json')
        if after['identity']['command']!=before['identity']['command']:break
        time.sleep(.05)
    check('fixture changed exec identity while retaining PID and listening socket',after['identity']['command']!=before['identity']['command'] and after['identity']['pid']==identity.pid and after['listeners']==before['listeners'])
    os.write(master,b'STOP 2\n');deadline=time.monotonic()+15
    while p.poll() is None and time.monotonic()<deadline:
        if select.select([master],[],[],.2)[0]:
            try:out+=os.read(master,65536)
            except OSError:break
    p.wait(timeout=5);os.close(master)
    check('later target identity change rejects entire plan before first signal',p.returncode!=0 and custom.poll() is None and identity.poll() is None,out.decode(errors='replace'))
    final=data('stop-service',custom.pid,identity.pid,'--yes','--json')
    time.sleep(.1)
    check('fresh multiple-service stop exits both, retains protected processes',custom.poll() is not None and identity.poll() is not None and agent.poll() is None and db.poll() is None,repr(final))
except Exception as e:results.append({'error':repr(e)})
finally:
    for p in children:
        if p.poll() is None:p.kill()
        p.wait()
    shutil.rmtree(root)
    print(json.dumps(results,indent=2));sys.exit(1 if any(x.get('passed') is False or 'error' in x for x in results) else 0)
