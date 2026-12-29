"""Twelve ORDA tasks, frozen before any model ran and graded by execution in tool4d (see orda_lab.py)."""
import json, re
import orda_lab as lab

SCHEMA="""4D 21 project. Database structure (dataclass: attributes):
Company: ID, name, countryCode, revenues; employees (1->N Employee)
Employee: ID, firstName, lastName, salary, birthDate, companyID, managerID, status (may be null); employer (N->1 Company), manager, assignments (1->N Assignment)
Assignment: ID, employeeID, projectID; employee, project
Project: ID, title; assignments
Product: ID, name, price, cost, status, note
LegacyNoPK (table without primary key): code, label
"""
M=lambda n:f"Write the project method {n}.4dm. "
J="Convert this classic code to ORDA. "
TASKS=[
("conv_or_and","classic",M("findStaff")+J+'It must return the entity selection (declare it as the result).\n```\nQUERY([Employee]; [Employee]firstName="Anna"; *)\nQUERY([Employee];  | ; [Employee]firstName="Bob"; *)\nQUERY([Employee];  & ; [Employee]salary>1500)\n```',"m","findStaff",'return findStaff().extract("ID")',[2]),
("conv_join","classic",M("acmeOpen")+J+'Return the entity selection. Also include employees whose status is null.\n```\nQUERY([Employee]; [Company]name="Acme"; *)\nQUERY([Employee];  & ; [Employee]status#"closed")\n```',"m","acmeOpen",'return acmeOpen().orderBy("ID").extract("ID")',[1,3,6]),
("many_to_many","classic",M("onBoth")+"It takes two project titles ($a : Text; $b : Text) and returns the entity selection of employees who are assigned to both projects.","m","onBoth",'return onBoth("Alpha"; "Beta").extract("ID")',[2]),
("no_pk","classic",M("legacyLabels")+"It takes a prefix ($prefix : Text) and returns a Collection with the label of every LegacyNoPK record whose code begins with the prefix. The structure cannot be changed.","m","legacyLabels",'CREATE RECORD([LegacyNoPK])\n[LegacyNoPK]code:="A1"\n[LegacyNoPK]label:="one"\nSAVE RECORD([LegacyNoPK])\nCREATE RECORD([LegacyNoPK])\n[LegacyNoPK]code:="B1"\n[LegacyNoPK]label:="two"\nSAVE RECORD([LegacyNoPK])\nreturn legacyLabels("A")',["one"]),
("dynamic_search","general",M("searchStaff")+"It takes $filter : Object with optional properties name (last name begins with) and minSalary, and returns the entity selection matching the properties that are present; with none present, all employees.","m","searchStaff",'return [searchStaff({name: "S"; minSalary: 2000}).length; searchStaff({name: "S"}).length; searchStaff({}).length; searchStaff({minSalary: 5000}).length]',[3,4,6,2]),
("raise_status","general",M("raiseSalary")+"It takes $ids : Collection and $amount : Real, adds the amount to the salary of those employees using ORDA, and returns a Collection of the IDs that could not be saved.","m","raiseSalary",'var $r : Collection:=raiseSalary([1; 2]; 10)\nreturn [$r.length; ds.Employee.get(1).salary; ds.Employee.get(2).salary; ds.Employee.get(3).salary]',[0,1010,2010,3000]),
("query_plan","general",M("planFor")+"It takes $name : Text, runs an ORDA query for employees with that last name, and returns the Object describing the planned query, so that a developer can see whether an index is used.","m","planFor",'return Position("index"; JSON Stringify(planFor("Smith")))>0',True),
("sum_related","general",M("payrollByCompany")+"It returns a Collection of objects {name; total; count}, one per company ordered by name: the total salary and number of its employees, using ORDA.","m","payrollByCompany",'return payrollByCompany().extract("name"; "n"; "total"; "t"; "count"; "c")',[{"n":"Acme","t":10000,"c":3},{"n":"Globex","t":6000,"c":2}]),
("event_validate","classes","Write the class file ProductEntity.4dm. Saving a product whose price is lower than its cost must be refused with the message \"Price below cost\", for every caller, using an ORDA event; other products save normally.","c","ProductEntity",'var $p : cs.ProductEntity:=ds.Product.new()\n$p.name:="x"\n$p.price:=1\n$p.cost:=2\nvar $s : Object:=Try($p.save())\nvar $ok : Boolean:=($s=Null) ? False : Bool($s.success)\n$p.price:=3\nvar $t : Object:=$p.save()\nreturn [$ok; $t.success; ds.Product.getCount()]',[False,True,1]),
("constructor","classes","Write the class file ProductEntity.4dm so that every new product created through ORDA starts with status \"draft\", and add a computed attribute margin (price minus cost) that is safe when either value is null.","c","ProductEntity",'var $p : cs.ProductEntity:=ds.Product.new()\nvar $m : Real:=$p.margin\n$p.price:=5\n$p.cost:=2\n$p.save()\nreturn [$p.status; $p.margin]',["draft",3]),
("restrict","classes","Write the class file Company.4dm so that every ORDA access to companies is automatically limited to those whose countryCode equals Storage.scope.country, and so that no company is visible when Storage.scope is null.","c","Company",'var $n : Integer:=ds.Company.all().length\nUse (Storage)\nStorage.scope:=New shared object("country"; "JP")\nEnd use\nreturn [$n; ds.Company.all().extract("name")]',[0,["Globex"]]),
("selection_fn","classes","Write the class file EmployeeSelection.4dm with a function payroll that returns the total salary of the selection, and a function wellPaid($min : Real) that returns the employees of this selection earning at least $min.","c","EmployeeSelection",'return [ds.Employee.all().payroll(); ds.Employee.all().wellPaid(4000).payroll()]',[21000,15000]),
]
ASK="\n\nReply with the complete source of that one file in a single code block."
def grade(t,ans):
    b=re.findall(r"```[\w.-]*[ \t]*\n(.*?)```",ans,re.S)
    if not b: return False,"no code block"
    code=max(b,key=len); kw={"classes":{t[4]:code}} if t[3]=="c" else {"methods":{t[4]:code}}
    for _ in range(3):
        r=lab.run("21R5",[("r",t[5])],timeout=20,**kw)[0]
        if "r" in r: return r["r"]==t[6],json.dumps(r["r"],ensure_ascii=False)[:300]
    return False,"no output"
