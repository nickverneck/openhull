"""Rebuild comparative plots with uv run --with matplotlib==3.11.2 validation/plot.py."""
import csv
import math
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

def rows(name):
    with Path(f"validation/{name}.csv").open() as file:
        return list(csv.DictReader(file))

plt.rcParams.update({"font.size": 9, "text.color": "#12374a", "axes.labelcolor": "#345567",
                     "axes.edgecolor": "#bdced5", "xtick.color":"#345567", "ytick.color":"#345567",
                     "grid.color": "#d6e1e6", "grid.linewidth": .65})
fig=plt.figure(figsize=(12,8.3),layout="constrained")
fig.suptitle("Naval SDK    /    Reference trials", x=.02,ha="left",fontsize=19,weight="bold")
colors=["#0b8281","#d27030","#314b8a"]
for i,(file,key,x,y,title,xlabel,ylabel) in enumerate([
    ("stability","id","heel_deg","gz_m","Sealed hulls at fixed trim","Heel (°)","Righting arm (m)"),
    ("sailing","revision","t","speed","Beam wind of 6 m/s, rudder pulse from 15 to 18 s","Time (s)","Speed (m/s)")]):
    ax=fig.add_subplot(2,2,i+1)
    ax.set_title(title,loc="left",weight="bold",pad=10)
    ax.grid()
    ax.set(xlabel=xlabel,ylabel=ylabel)
    for family,label,color in zip("ABC",["Mono","Cat","Tri"],colors):
        series=[r for r in rows(file) if r[key][0]==family and r.get("ballast_dx_m","0")=="0" and float(r[x])>=0]
        ax.plot([float(r[x]) for r in series],[float(r[y]) for r in series],label=label,color=color,lw=2)
    ax.legend(ncols=3,frameon=False,loc="upper left" if i else "lower left")
ax=fig.add_subplot(223,projection="polar")
ax.set_theta_zero_location("N")
ax.set_theta_direction(-1)
ax.set_thetamin(0)
ax.set_thetamax(180)
ax.set_title("Experimental monohull polar (m/s)",weight="bold",pad=16)
for wind,color in zip("468",colors):
    data=[r for r in rows("polar") if r["wind"]==wind and r["status"]=="ok"]
    ax.plot([math.radians(float(r["twa"])) for r in data],[float(r["speed"]) for r in data],"o-",ms=3,color=color,label=f"{wind} m/s")
ax.legend(frameon=False,loc="center left",bbox_to_anchor=(-.4,.5),title="True wind")
ax=fig.add_subplot(224)
ax.set_title("Fixed loading, tow speed of 2 m/s",loc="left",weight="bold",pad=10)
ax.set(xlabel="Viscous resistance (N)",ylabel="Initial transverse GM (m)")
ax.grid()
for label,color,field in [("Screened","#85a9bd","live"),("Refined Pareto front",colors[1],"study")]:
    data=[r for r in rows("candidates") if field=="live" or r["pareto"]=="true"]
    ax.scatter([float(r["drag_"+field]) for r in data],[float(r["gm_"+field]) for r in data],s=7,c=color,label=label,zorder=3)
ax.legend(frameon=False,loc="upper left")
fig.supxlabel("Model outputs only    •    Equal length and sail area, different loading    •    Four unconverged polar points omitted",size=10)
fig.savefig("docs/images/trials.png",dpi=145)
