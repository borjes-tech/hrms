# End-to-end checks of the HR plugins against a running kernel.
#
# Needs: the server running, an organization with hr and hr_payroll installed, and a user who holds
# hr.hr_user, hr.hr_manager, hr_payroll.payroll_admin and hr_payroll.payroll_clerk, working in a company.
#
# Usage: python3 hr_e2e.py [--base http://localhost:7890] [--org main] [--user hr_admin] [-n 6] [-v]
# Every run makes fresh departments and people, so it can run again on the same organization.
import argparse, json, secrets, sys, time, urllib.error, urllib.request
from datetime import date, timedelta

ap = argparse.ArgumentParser()
ap.add_argument("--base", default="http://localhost:7890")
ap.add_argument("--org", default="main")
ap.add_argument("--user", default="hr_admin")
ap.add_argument("--password", default="Test-pass-123")
ap.add_argument("-n", type=int, default=6, help="people to hire (the pay run pages through them two at a time)")
ap.add_argument("-v", action="store_true")
args = ap.parse_args()
RUN = secrets.token_hex(3)


class Failed(Exception):
    def __init__(self, status, data):
        super().__init__(f"{status}: {json.dumps(data)[:400]}")
        self.status, self.data = status, data


class Session:
    def __init__(self, username):
        self.cookies = {"aether_csrf": secrets.token_hex(16)}
        self.post("/api/auth/login", {"username": username, "password": args.password})
        try:
            self.post("/api/auth/org", {"org": args.org})
        except Failed as failure:
            if failure.status != 404:
                raise

    def post(self, path, body, method="POST"):
        request = urllib.request.Request(args.base + path, data=json.dumps(body).encode(), method=method)
        request.add_header("content-type", "application/json")
        request.add_header("origin", args.base)
        request.add_header("x-csrf-token", self.cookies["aether_csrf"])
        request.add_header("cookie", "; ".join(f"{k}={v}" for k, v in self.cookies.items()))
        try:
            response = urllib.request.urlopen(request)
            status, raw, headers = response.status, response.read(), response.headers
        except urllib.error.HTTPError as error:
            status, raw, headers = error.code, error.read(), error.headers
        for cookie in headers.get_all("set-cookie") or []:
            name, _, rest = cookie.partition("=")
            self.cookies[name.strip()] = rest.split(";")[0]
        data = json.loads(raw) if raw else None
        if status >= 400:
            raise Failed(status, data)
        return data

    def call(self, plugin, function, body=None):
        answer = self.post(f"/api/plugins/{plugin}/{function}", body or {})
        if args.v:
            print(f"    {plugin}.{function} -> {json.dumps(answer)[:300]}")
        return answer


results = []


def check(name, condition, detail=""):
    results.append((name, bool(condition)))
    print(("  ok    " if condition else "  FAIL  ") + name + ("" if condition else f"  [{detail}]"))


# Words of the database or kernel that a person should never see in a message.
INTERNALS = ("index", "Database", "record `", "mdl_", "THROW", "SurrealQL")

hr = Session(args.user)
companies = hr.call("company", "list_companies", {})["rows"]
company = next((c for c in companies if c.get("is_default")), companies[0])
hr.post("/api/ui/company", {"id": company["id"]}, method="PUT")

print("1. hiring: one number series unless the pattern prints the department")
deps = [hr.call("hr", "create_department", {"name": f"{name} {RUN}"})["id"] for name in ("Ops", "Sales")]
people = []
for i in range(args.n):
    person = hr.call("hr", "hire_employee", {"first_name": f"P{i}", "last_name": RUN, "email": f"p{i}{RUN}@test.local",
                                             "department": deps[i % 2], "hire_date": "2020-01-01"})
    people.append(person)
numbers = [p.get("employee_no") for p in people]
check(f"{args.n} people in two departments get {args.n} different employee numbers",
      len(set(numbers)) == len(numbers) and None not in numbers, numbers)

print("2. messages")
first = people[0]
try:
    hr.call("hr", "add_employment", {"employee": first["id"], "date_from": "2020-01-01", "job_title": "Again"})
    check("terms on a day that already has terms are refused", False, "was allowed")
except Failed as failure:
    message = json.dumps(failure.data)
    check("terms on a day that already has terms are refused in plain words",
          "already has terms" in message and not any(w in message for w in INTERNALS), message)

print("3. pay run: every payslip, one page at a time")
currency = next(c for c in hr.call("currency", "list_currencies", {"limit": 200})["rows"] if c["is_base"])
for person in people:
    terms = hr.call("hr", "employment_history", {"employee": person["id"]})
    hr.call("hr", "update_employment", {"id": terms[0]["id"], "wage": "15000", "currency": currency["id"], "pay_frequency": "monthly"})
hr.call("hr_payroll", "create_pay_component", {"code": f"b{RUN}", "label": "Basic", "kind": "earning", "formula": "base_salary"})
hr.call("hr_payroll", "compose_structure", {"code": f"S{RUN}", "version": "1", "name": f"E2E {RUN}",
                                             "currency": currency["code"], "components": [f"b{RUN}"]})
for person in people:
    hr.call("hr_payroll", "assign_structure", {"employee": person["id"], "structure": f"S{RUN}", "valid_from": "2020-01-01"})
# One run per period: take the latest month (back to 2020) that has none yet, so the test can run again.
run = None
for year in range(2025, 2019, -1):
    for month in range(12, 0, -1):
        last = (date(year + month // 12, month % 12 + 1, 1) - timedelta(days=1)).day
        try:
            run = hr.call("hr_payroll", "create_pay_run", {"name": f"E2E {RUN}", "period_start": f"{year}-{month:02d}-01",
                                                           "period_end": f"{year}-{month:02d}-{last}"})
            break
        except Failed as failure:
            if "already a run" not in json.dumps(failure.data):
                raise
    if run:
        break
hr.call("hr_payroll", "start_pay_run", {"id": run["id"]})
started = time.time()
while time.time() - started < 300:
    progress = hr.call("hr_payroll", "pay_run_progress", {"id": run["id"]})
    if progress.get("status") in ("calculated", "failed", "error"):
        break
    time.sleep(2)
check("the pay run calculates", progress.get("status") == "calculated", progress)
slips, offset, total = [], 0, None
while True:
    page = hr.call("hr_payroll", "list_payslips", {"run": run["id"], "limit": 2, "offset": offset})
    total = page["total"]
    slips += page["rows"]
    offset += 2
    if offset >= total or not page["rows"]:
        break
mine = [s for s in slips if s.get("employee") in {p["id"] for p in people}]
check(f"the payslips list says it holds {args.n} and pages through all of them",
      total >= args.n and len({s["id"] for s in slips}) == total and len(mine) == args.n, (total, len(slips), len(mine)))

passed = sum(1 for _, ok in results if ok)
print(f"\n{passed}/{len(results)} checks passed (run {RUN})")
sys.exit(0 if passed == len(results) else 1)
