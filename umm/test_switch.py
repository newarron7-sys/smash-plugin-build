from pathlib import Path
import subprocess,re,json,os
p=Path(__file__).resolve().parent
out=p/'checks-switch';out.mkdir(exist_ok=True)
os.chdir(p)
rustc=os.environ.get('RUSTC','rustc')
logs=[];total=0
for file in ['src/stage_policy.rs','src/switch_policy.rs','src/shortcut_compat.rs','src/stocks.rs','src/menu_text.rs','src/resource_index.rs','src/coating_policy.rs','src/power_policy.rs','src/settings.rs','src/dashboard.rs','ui-tests.rs','tests_albums.rs','extra-tests.rs','src/vitals.rs','src/parameter_scope.rs','src/lab_policy.rs','src/cpu.rs','src/shortcut_policy.rs']:
 exe=out/(Path(file).stem+'-tests.exe')
 r=subprocess.run([rustc,'--edition=2021','--test',str(p/file),'-o',str(exe)],capture_output=True,text=True)
 assert r.returncode==0,r.stderr
 r=subprocess.run([str(exe)],capture_output=True,text=True);logs += [file,r.stdout,r.stderr]
 assert r.returncode==0,r.stdout+r.stderr
 n=int(re.search(r'test result: ok\. (\d+) passed',r.stdout)[1]);total+=n
 if file=='ui-tests.rs':
  r=subprocess.run([str(exe),'--ignored','--exact','menu::all_sections_bind_only_private_type'],capture_output=True,text=True)
  assert r.returncode==0 and '1 passed' in r.stdout,r.stdout+r.stderr
  logs+=[r.stdout];total+=1;n+=1
  r=subprocess.run([str(exe),'--ignored','--exact','custom_selection_plays_exact_id'],capture_output=True,text=True)
  assert r.returncode==0 and '1 passed' in r.stdout,r.stdout+r.stderr
  logs+=[r.stdout];total+=1;n+=1
  r=subprocess.run([str(exe),'--ignored','--exact','installed_stage_pages'],capture_output=True,text=True)
  assert r.returncode==0 and '1 passed' in r.stdout,r.stdout+r.stderr
  logs+=[r.stdout];total+=1;n+=1
  r=subprocess.run([str(exe),'--ignored','--exact','added_costume_review'],capture_output=True,text=True)
  assert r.returncode==0 and '1 passed' in r.stdout,r.stdout+r.stderr
  logs+=[r.stdout];total+=1;n+=1
  r=subprocess.run([str(exe),'--ignored','--exact','custom_moveset_pages'],capture_output=True,text=True)
  assert r.returncode==0 and '1 passed' in r.stdout,r.stdout+r.stderr
  logs+=[r.stdout];total+=1;n+=1
 print(file,n)
(out/'host-tests.txt').write_text('\n'.join(logs));(out/'result.json').write_text(json.dumps({'passed':total}))
print('TOTAL',total)

