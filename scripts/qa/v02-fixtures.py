#!/usr/bin/env python3
"""Independent disposable v0.2 CLI checks; never targets non-fixture PIDs."""
import json, os, pathlib, pty, select, shutil, signal, subprocess, sys, tempfile, time

APP = pathlib.Path(sys.argv[1] if len(sys.argv)>1 else 'target/debug/sherlock').resolve()
NODE = shutil.which('node')
RESULTS=[]
children=[]
root=pathlib.Path(tempfile.mkdtemp(prefix='wir-independent-v02-')).resolve()

def check(label, condition, detail=''):
    RESULTS.append({'check':label,'passed':bool(condition),'detail':detail})
    if not condition: raise AssertionError(label+': '+detail)

def cmd(*args):
    r=subprocess.run([str(APP),*map(str,args)],capture_output=True,text=True,timeout=20)
    if r.returncode: raise AssertionError(f'{args}: {r.returncode}: {r.stderr}')
    return json.loads(r.stdout)

def launch(folder,name,source):
    f=folder/name;f.write_text(source)
    p=subprocess.Popen([NODE,str(f)],cwd=folder,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    children.append(p)
    ready=p.stdout.readline().strip()
    if not ready: raise AssertionError('fixture not ready: '+p.stderr.read())
    return p,json.loads(ready)

SERVER="const net=require('net');const s=net.createServer();s.listen(0,'127.0.0.1',()=>console.log(JSON.stringify({pid:process.pid,port:s.address().port})));"

try:
    a=root/'project-a';b=root/'project-b';wt=root/'worktree-a';
    for d in (a,b,wt): d.mkdir()
    (a/'.git').mkdir();(b/'.git').mkdir();(wt/'.git').write_text('gitdir: ../project-a/.git/worktrees/a\n')
    p1,d1=launch(a,'server-one.js',SERVER)
    p2,d2=launch(a,'server-two.js',SERVER)
    control,dc=launch(b,'control.js',SERVER)
    work,dw=launch(wt,'worktree.js',SERVER)
    watcher,dwatch=launch(a,'watcher.js',"console.log(JSON.stringify({pid:process.pid}));setInterval(()=>{},1000);")
    # Generic helper keeps no socket. A launcher filename provides observed package-launcher evidence.
    launch_source="""const cp=require('child_process'),fs=require('fs');
const server=cp.spawn(process.execPath,['-e',%s],{stdio:['ignore','pipe','inherit']});
const helper=cp.spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{stdio:'ignore'});
server.stdout.once('data',d=>{console.log(JSON.stringify({pid:process.pid,server:server.pid,helper:helper.pid,serverData:JSON.parse(d)}));});
setInterval(()=>{if(fs.existsSync('add-child')){fs.unlinkSync('add-child');const c=cp.spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{stdio:'ignore'});fs.writeFileSync('added-child',String(c.pid));}},50);
""" % json.dumps(SERVER)
    tree,dt=launch(a,'npm-cli.js',launch_source)
    fixture_pids={p.pid for p in children}|{dt['server'],dt['helper']}
    inv=cmd('list','--all','--group','project','--tree','--json','--project',root)
    projects=inv['projects'];services=inv['services']
    check('project folders and worktree marker grouped distinctly',len({p['id'] for p in projects if p['path'] in map(str,(a,b,wt))})==3)
    check('same-project independent servers remain separate services',any(s['root_pid']==p1.pid for s in services) and any(s['root_pid']==p2.pid for s in services))
    tree_service=next(s for s in services if s['root_pid']==tree.pid)
    check('launcher/server/helper hierarchy forms one service',set(tree_service['pids'])=={tree.pid,dt['server'],dt['helper']},repr(tree_service))
    filtered=cmd('list','--all','--project',root,'--runtime','node','--kind','server','--json')
    ids={p['identity']['pid'] for p in filtered['processes']}
    check('runtime + purpose AND filter keeps servers, removes nonsocket helpers',p1.pid in ids and p2.pid in ids and watcher.pid not in ids and dt['helper'] not in ids)
    dry=cmd('stop-service',tree.pid,'--dry-run','--json')
    check('dry run exact captured target set', {p['identity']['pid'] for p in dry['targets']}=={tree.pid,dt['server'],dt['helper']})
    check('dry run leaves targets alive',all(os.kill(pid,0) is None for pid in (tree.pid,dt['server'],dt['helper'])))
    # Pause at actual interactive review, mutate membership, then confirm captured count.
    master,slave=pty.openpty()
    stop=subprocess.Popen([str(APP),'stop-service',str(tree.pid)],stdin=slave,stdout=slave,stderr=slave,close_fds=True)
    os.close(slave); out=b''; deadline=time.monotonic()+15
    while b'Type STOP' not in out and time.monotonic()<deadline:
        if select.select([master],[],[],.2)[0]: out+=os.read(master,65536)
    check('interactive bulk review shown',b'Type STOP' in out,out.decode(errors='replace'))
    (a/'add-child').write_text('1')
    for _ in range(100):
        if (a/'added-child').exists(): break
        time.sleep(.05)
    added=int((a/'added-child').read_text());fixture_pids.add(added)
    os.write(master,f'STOP {len(dry["targets"])}\n'.encode())
    deadline=time.monotonic()+15
    while stop.poll() is None and time.monotonic()<deadline:
        if select.select([master],[],[],.2)[0]:
            try:out+=os.read(master,65536)
            except OSError:break
    stop.wait(timeout=5);os.close(master)
    check('membership change refuses reviewed plan',stop.returncode!=0,out.decode(errors='replace'))
    check('membership rejection sends no signals to captured targets',all(os.kill(pid,0) is None for pid in (tree.pid,dt['server'],dt['helper'],added)))
    stopped=cmd('stop-service',tree.pid,'--yes','--json')
    check('reviewed service stop reports each target',len(stopped)==4,repr(stopped))
    check('other same-project service and other project survive',all(p.poll() is None for p in (p1,p2,control,work,watcher)))
    project_preview=cmd('stop-project',a,'--dry-run','--json')
    planned={p['identity']['pid'] for p in project_preview['targets']}
    check('project preview includes independent servers, excludes unrelated project and nonwatch helper',p1.pid in planned and p2.pid in planned and control.pid not in planned and work.pid not in planned and watcher.pid not in planned,repr(project_preview))
    project_result=cmd('stop-project',a,'--yes','--json')
    time.sleep(.1)
    check('project stop exits selected servers and retains controls',p1.poll() is not None and p2.poll() is not None and control.poll() is None and work.poll() is None and watcher.poll() is None,repr(project_result))
except Exception as e:
    RESULTS.append({'error':repr(e)})
finally:
    # Only captured descendants and children owned by this disposable fixture are cleaned up.
    for pid in locals().get('fixture_pids',set()):
        try:os.kill(pid,signal.SIGKILL)
        except ProcessLookupError:pass
    for p in children:
        if p.poll() is None:p.kill()
        p.wait()
    shutil.rmtree(root)
    print(json.dumps(RESULTS,indent=2))
    sys.exit(1 if any(x.get('passed') is False or 'error' in x for x in RESULTS) else 0)
