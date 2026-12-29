"""ORDA lab: build a disposable 4D project with data, run each probe in its own method, report."""
import json, os, shutil, subprocess, sys, tempfile, glob
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
BUILDS={"21R5":"/Applications/tool4d/tool4d/21R5B/100227/tool4d.app/Contents/MacOS/tool4d",
"21R4":"/Applications/tool4d/tool4d/21R4/100224/tool4d.app/Contents/MacOS/tool4d",
"21.3":"/Applications/4D 21.3 LTS (100719)/tool4d.app/Contents/MacOS/tool4d"}
T=[ # table: (name, extra, fields[(name,type,opts)], pk list)
("Company",[("ID",4,"pk"),("name",10,""),("countryCode",10,""),("revenues",6,"")],["ID"]),
("Employee",[("ID",4,"pk"),("firstName",10,""),("lastName",10,"ix"),("salary",6,"ix"),("birthDate",8,""),("companyID",4,"ix"),("managerID",4,"ix"),("info",21,""),("status",10,""),("active",1,""),("startTime",9,"")],["ID"]),
("Project",[("ID",4,"pk"),("title",10,"")],["ID"]),
("Assignment",[("ID",4,"pk"),("employeeID",4,"ix"),("projectID",4,"ix"),("role",10,"")],["ID"]),
("Product",[("ID",4,"pk"),("name",10,""),("price",6,""),("cost",6,""),("status",10,""),("note",10,"")],["ID"]),
("Country",[("ID",4,"pk"),("code",10,"un"),("label",10,"")],["ID"]),
("LegacyNoPK",[("code",10,""),("label",10,"")],[]),
("LegacyComposite",[("orderNo",4,""),("lineNo",4,""),("qty",4,"")],["orderNo","lineNo"]),
("Trig",[("ID",4,"pk"),("name",10,""),("stampText",10,"")],["ID"]),
]
R=[("Employee","companyID","Company","ID","employer","employees",False),("Employee","managerID","Employee","ID","manager","directReports",False),
("Assignment","employeeID","Employee","ID","employee","assignments",False),("Assignment","projectID","Project","ID","project","assignments",False),
("Company","countryCode","Country","code","country","companies",False)]
def catalog(auto=False):
    tid={t[0]:i+1 for i,t in enumerate(T)}; fid={(t[0],f[0]):j+1 for t in T for j,f in enumerate(t[1])}
    U=lambda p,t,f=0:(f"{p}{t:03d}{f:04d}").ljust(32,"0")
    ref=lambda t,f:f'<field_ref uuid="{U("F",tid[t],fid[t,f])}" name="{f}"><table_ref uuid="{U("A",tid[t])}" name="{t}"/></field_ref>'
    o=['<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE base SYSTEM "http://www.4d.com/dtd/2007/base.dtd" >',f'<base name="Lab" uuid="{"B".ljust(32,"0")}" collation_locale="en-gb">','<schema name="DEFAULT_SCHEMA"/>']
    for n,fs,pk in T:
        tr=' prevent_journaling="true"'
        o.append(f'<table name="{n}" uuid="{U("A",tid[n])}" id="{tid[n]}"{tr}>')
        for f,ty,op in fs:
            a=' limiting_length="80"' if ty==10 else ' blob_switch_size="2147483647"' if ty==21 else ''
            if op=="pk":a+=' unique="true" autosequence="true" not_null="true"'
            if op=="un":a+=' unique="true"'
            if op!="pk" and f in pk:a+=' not_null="true"'
            o.append(f'<field name="{f}" uuid="{U("F",tid[n],fid[n,f])}" type="{ty}"{a} id="{fid[n,f]}"/>')
        for p in pk:o.append(f'<primary_key field_name="{p}" field_uuid="{U("F",tid[n],fid[n,p])}"/>')
        if n=="Trig":o.append('<table_extra trigger_insert="true" trigger_update="true"/>')
        o.append('</table>')
    for i,(a,b,c,d,n1,nn,au) in enumerate(R):
        v="true" if auto else "false"
        o.append(f'<relation name_Nto1="{n1}" name_1toN="{nn}" uuid="{U("D",i+1)}" auto_load_Nto1="{v}" auto_load_1toN="false" integrity="none" state="1"><related_field kind="source">{ref(a,b)}</related_field><related_field kind="destination">{ref(c,d)}</related_field></relation>')
    for n,fs,pk in T:
        for f,ty,op in fs:
            if op: o.append(f'<index kind="regular" unique_keys="{"true" if op in("pk","un") else "false"}" uuid="{U("C",tid[n],fid[n,f])}" type="{1 if op!="ix" else 3}">{ref(n,f)}</index>')
    o.append('<base_extra><journal_file journal_file_enabled="false"/></base_extra></base>')
    return "\n".join(o)
SEED='''var $c; $d; $e; $m; $p; $q; $a; $x : Object
$x:=ds.Country.new()
$x.code:="FR"
$x.label:="France"
$x.save()
$x:=ds.Country.new()
$x.code:="JP"
$x.label:="Japan"
$x.save()
$c:=ds.Company.new()
$c.name:="Acme"
$c.countryCode:="FR"
$c.revenues:=100
$c.save()
$d:=ds.Company.new()
$d.name:="Globex"
$d.countryCode:="JP"
$d.revenues:=900
$d.save()
var $rows : Collection:=[["Anna"; "Smith"; 1000; "open"; 1]; ["Bob"; "smith"; 2000; "closed"; 2]; ["Chloé"; "Müller"; 3000; Null; 1]; ["Dan"; "Jones"; 4000; "open"; 2]; ["Eve"; "Smythe"; 5000; "closed"; 0]; ["Finn"; "Stone"; 6000; "open"; 1]]
var $r : Collection
For each ($r; $rows)
	$e:=ds.Employee.new()
	$e.firstName:=$r[0]
	$e.lastName:=$r[1]
	$e.salary:=$r[2]
	If ($r[3]#Null)
		$e.status:=$r[3]
	End if
	If ($r[4]#0)
		$e.employer:=ds.Company.get($r[4])
	End if
	$e.info:={city: "Paris"; tags: ["a"; "b"]}
	$e.birthDate:=!2000-01-01!
	$e.save()
End for each
$m:=ds.Employee.get(1)
For each ($e; ds.Employee.query("ID in :1"; [2; 3]))
	$e.manager:=$m
	$e.save()
End for each
$p:=ds.Project.new()
$p.title:="Alpha"
$p.save()
$q:=ds.Project.new()
$q.title:="Beta"
$q.save()
For each ($r; [[1; 1]; [2; 1]; [2; 2]; [4; 2]])
	$a:=ds.Assignment.new()
	$a.employee:=ds.Employee.get($r[0])
	$a.project:=ds.Project.get($r[1])
	$a.save()
End for each
'''
def run(build,probes,classes=None,methods=None,auto=False,files=None,compiled=False,keep=None,timeout=15):
    tmp=Path(tempfile.mkdtemp(prefix="orda_",dir=os.environ.get("LABTMP") or None)); root=tmp/"Lab"
    src=root/"Project/Sources"; (src/"Methods").mkdir(parents=True); (src/"Classes").mkdir()
    (root/"Project/Lab.4DProject").write_text('{"compatibilityVersion":2100,"tokenizedText":false}')
    (src/"catalog.4DCatalog").write_text(catalog(auto))
    for k,v in (files or {}).items(): p=root/k; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(v)
    for k,v in (classes or {}).items(): (src/"Classes"/f"{k}.4dm").write_text(v)
    for k,v in (methods or {}).items(): (src/"Methods"/f"{k}.4dm").write_text(v)
    (src/"Methods/seed.4dm").write_text(SEED)
    (src/"Methods/onErr.4dm").write_text('')
    for i,(n,c) in enumerate(probes): (src/"Methods"/f"P{i}.4dm").write_text("#DECLARE() : Variant\n"+c+"\n")
    m=["var $out : Object:={}","var $v : Variant","MESSAGES OFF",'ON ERR CALL("onErr")',"Try","\tseed","Catch",'\t$out.seedError:=Last errors.extract("message")',"End try",'$out.counts:={e: ds.Employee.getCount(); a: ds.Assignment.getCount()}']
    for i,(n,c) in enumerate(probes):
        k=json.dumps(n)
        m+=["Try",f"\t$v:=P{i}",f"\t$out[{k}]:=$v","Catch",f'\t$out[{k}]:={{ERR: Last errors.extract("errCode"; "c"; "message"; "m")}}',"End try",'File("/PACKAGE/out.json").setText(JSON Stringify($out))']
    m+=["QUIT 4D"]
    (src/"Methods/main.4dm").write_text("\n".join(m))
    note=""
    try:
        r=subprocess.run([BUILDS[build],"--project",str(root/"Project/Lab.4DProject"),"--startup-method=main","--create-data","--data",str(root/"Data/data.4DD"),"--skip-onstartup"],capture_output=True,text=True,timeout=timeout)
        note=(r.stdout+r.stderr)[-1500:]
    except subprocess.TimeoutExpired: note="TIMEOUT"
    f=root/"out.json"
    text=f.read_text() if f.exists() else "{}"
    try: res=json.loads(text)
    except ValueError: res={"unparsable":text}  # e.g. a function reference, which JSON Stringify writes as <<Native Function: ... >>
    logs={p.name:p.read_text(errors="replace")[:1500] for p in root.glob("Logs/Roles*")}
    shutil.rmtree(tmp,ignore_errors=True) if not keep else None
    return res,note,logs,str(root)
def main(probes,builds=("21R5","21.3"),**kw):
    with ThreadPoolExecutor(3) as ex: out=dict(zip(builds,ex.map(lambda b:run(b,probes,**kw),builds)))
    a=out[builds[0]]
    keys=["seedError","counts"]+[n for n,_ in probes]
    for k in keys:
        vals=[json.dumps(out[b][0].get(k,"<none>"),ensure_ascii=False) for b in builds]
        print(f"* {k}: {vals[0][:900]}"+("" if len(set(vals))==1 else "".join(f"\n    !! {b}: {v[:500]}" for b,v in zip(builds[1:],vals[1:]) if v!=vals[0])))
    for b in builds:
        if out[b][2] or not out[b][0] or "TIMEOUT" in out[b][1]: print(b,"note:",out[b][1][-700:],out[b][2])
