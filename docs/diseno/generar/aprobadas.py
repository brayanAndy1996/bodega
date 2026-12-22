"""Las 18 pantallas que aprobó el usuario el 2026-12-22. No se cambian: una corrección va en otro archivo con sufijo «b»."""
from kit import *
basket=f'''<div aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 402px; height: 340px">
{im("hoja",74,"position: absolute; left: 6px; top: 4px; transform: rotate(-24deg); opacity: 0.9")}
{im("hoja",54,"position: absolute; right: 14px; top: 26px; transform: rotate(38deg); opacity: 0.85")}
{im("baguette",150,"position: absolute; left: 196px; top: 6px; transform: rotate(-32deg)")}
{im("lechuga",132,"position: absolute; left: 50px; top: 38px; transform: rotate(-14deg)")}
{im("jugo",112,"position: absolute; left: 172px; top: 30px; transform: rotate(6deg)")}
{im("leche",112,"position: absolute; left: 112px; top: 52px; transform: rotate(-5deg)")}
{im("lata",104,"position: absolute; left: 222px; top: 72px; transform: rotate(10deg)")}
{im("canasta",236,"position: absolute; left: 77px; top: 74px; filter: drop-shadow(0 18px 18px rgba(60,50,30,0.22))")}
{im("tomate",84,"position: absolute; left: 34px; top: 232px; filter: drop-shadow(0 8px 8px rgba(60,50,30,0.2))")}
{im("platano",92,"position: absolute; left: 268px; top: 222px; filter: drop-shadow(0 8px 8px rgba(60,50,30,0.2))")}
</div>'''
screen('Main','Bienvenida',f'''<div style="width: 56px; height: 56px; border-radius: 50%; background: rgba(255,255,255,0.75); display: flex; align-items: center; justify-content: center">{ic("scan",27,GRN,2)}</div>
<h1 style="margin: 14px 0 0; font-size: 39px; line-height: 1.14; font-weight: 700; letter-spacing: -0.5px"><span style="color: {GRN}">Tu bodega,</span><br>en tu celular</h1>
<p style="margin: 0; max-width: 300px; font-size: 17px; line-height: 1.5; color: {MUT}">Escanea, vende y lleva la cuenta de tu stock y tus fiados.</p>
{btn("Empezar","Inicio.dc.html",st="align-self: flex-start; min-width: 190px; margin-top: 4px")}''',over=basket+foot(f'<div style="{CARD}; border-radius: 26px; min-height: 56px; padding: 10px 18px; display: flex; align-items: center; justify-content: center; gap: 10px; font-size: 15px; font-weight: 500">{ic("check",21,GRN,2.4)}<span>Funciona sin internet</span></div>'),gap=12)
quick=[('baguette','Pan','S/ 0.30'),('huevo','Huevo','S/ 0.70'),('papa','Papa','S/ 3.50/kg'),('queso','Queso','S/ 22/kg'),('limon','Limón','S/ 6/kg'),('platano','Plátano','S/ 0.50'),('jabon','Jabón','S/ 2.50')]
q=''.join(f'<button type="button" aria-label="Agregar {n}, {p}" style="border: 0; padding: 0; background: transparent; font: inherit; color: {INK}; cursor: pointer; display: flex; flex-direction: column; align-items: center; gap: 5px">{pic(i,64,46)}<span style="font-size: 13px; font-weight: 500">{n}</span></button>' for i,n,p in quick)
q+=f'<button type="button" aria-label="Agregar otro monto" style="border: 0; padding: 0; background: transparent; font: inherit; color: {INK}; cursor: pointer; display: flex; flex-direction: column; align-items: center; gap: 5px"><span style="width: 64px; height: 64px; box-sizing: border-box; border-radius: 16px; border: 1.5px dashed {GRN}; display: flex; align-items: center; justify-content: center">{ic("plus",24,GRN,2.2)}</span><span style="font-size: 13px; font-weight: 500">Otro monto</span></button>'
best=''.join(f'<div style="{CARD}; padding: 10px; display: flex; flex-direction: column; gap: 4px"><div style="display: flex; justify-content: center">{im(i,64)}</div><span style="font-size: 14px; font-weight: 500; line-height: 1.25">{n}</span><div style="display: flex; align-items: center; justify-content: space-between"><strong style="font-size: 15px; font-weight: 600; white-space: nowrap">{p}</strong><button type="button" aria-label="Agregar {n}" style="width: 44px; height: 44px; margin: -6px -8px -8px 0; border: 0; padding: 0; background: transparent; cursor: pointer; display: flex; align-items: center; justify-content: center"><span style="width: 30px; height: 30px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("plus",17,"#ffffff",2.6)}</span></button></div></div>' for i,n,p in [('leche','Leche','S/ 4.50'),('gaseosa','Gaseosa','S/ 3.00'),('arroz','Arroz 1 kg','S/ 5.60')])
screen('Inicio','Inicio',f'''<header style="display: flex; align-items: center; justify-content: space-between; gap: 10px"><div style="display: flex; align-items: center; gap: 10px">{im("tienda",44)}<div><p style="margin: 0; font-size: 14px; color: {MUT}">Buenos días</p><h1 style="margin: 0; font-size: 20px; line-height: 1.2; font-weight: 600">Bodega Rosita</h1></div></div>{rnd("bell","Avisos: 4 por revisar","Avisos.dc.html",badge="4")}</header>
{search("Buscar por nombre o código")}
<section aria-label="Ventas de hoy" style="position: relative; height: 126px; box-sizing: border-box; padding: 16px 18px; border-radius: 22px; overflow: hidden; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid rgba(255,255,255,0.9); box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><p style="margin: 0; font-size: 14px; color: {INK}">Hoy vendiste</p><p style="margin: 0; font-size: 31px; line-height: 1.2; font-weight: 700">S/ 57.50</p><a href="Resumen.dc.html" style="margin-top: 1px; min-height: 44px; display: inline-flex; align-items: center; gap: 6px; color: {GRN}; font-size: 15px; font-weight: 600; text-decoration: none">Ver resumen {ic("arrow",18,GRN,2.2)}</a>
<div aria-hidden="true">{im("lechuga",62,"position: absolute; right: 74px; top: 8px; transform: rotate(-12deg)")}{im("baguette",70,"position: absolute; right: 4px; top: 2px; transform: rotate(-28deg)")}{im("canasta",112,"position: absolute; right: 16px; top: 22px")}</div></section>
{h2("Sin código de barras","<span style=\"font-size: 14px; color: "+MUT+"\">Toca para agregar</span>")}
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px 8px">{q}</div>
{h2("Lo más vendido",more("Ver todos","Productos.dc.html"))}
<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">{best}</div>''',active='Inicio',gap=13)
def row(i,name,sub,right,href=None,sc=MUT,box=56,s=42,last=False):
    t='a' if href else 'div'; h=f' href="{href}"' if href else ''
    return f'<{t}{h} style="{CARD}; padding: 9px 14px 9px 9px; display: flex; align-items: center; gap: 12px; color: {INK}; text-decoration: none">{pic(i,box,s)}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{name}</strong><span style="font-size: 13px; color: {sc}">{sub}</span></div>{right}</{t}>'
def price(p,c=INK): return f'<strong style="font-size: 16px; font-weight: 600; white-space: nowrap; color: {c}">{p}</strong>'
def chips(items,on=0):
    return '<div style="display: flex; gap: 8px; flex-wrap: wrap">'+''.join(f'<button type="button" aria-pressed="{"true" if i==on else "false"}" style="min-height: 44px; padding: 0 {15}px; border-radius: 22px; border: 1px solid #ffffff; background: {GB if i==on else "rgba(255,255,255,0.78)"}; color: {"#ffffff" if i==on else INK}; font: inherit; font-size: 14px; font-weight: 600; white-space: nowrap; cursor: pointer">{t}</button>' for i,t in enumerate(items))+'</div>'
def seg(items,on=0):
    return f'<div style="display: grid; grid-template-columns: repeat({len(items)}, minmax(0, 1fr)); gap: 4px; padding: 4px; border-radius: 26px; background: rgba(255,255,255,0.6)">'+''.join(f'<button type="button" aria-pressed="{"true" if i==on else "false"}" style="min-height: 44px; border: 0; border-radius: 22px; background: {"#ffffff" if i==on else "transparent"}; color: {GRN if i==on else INK}; box-shadow: {"0 4px 12px rgba(31,84,68,0.12)" if i==on else "none"}; font: inherit; font-size: 15px; font-weight: 600; cursor: pointer">{t}</button>' for i,t in enumerate(items))+'</div>'
def field(label,val,pre='',post='',ph='',extra='',big=False):
    return f'<label style="display: flex; flex-direction: column; gap: 6px; min-width: 0; flex: 1"><span style="font-size: 14px; font-weight: 500">{label}</span><span style="height: 52px; box-sizing: border-box; padding: 0 {5 if extra else 16}px 0 16px; border-radius: 16px; background: rgba(255,255,255,0.9); border: 1px solid #ffffff; display: flex; align-items: center; gap: 8px"><span style="color: {MUT}; font-size: 15px">{pre}</span><input type="text" value="{val}" placeholder="{ph}" style="flex: 1; min-width: 0; width: 100%; border: 0; outline: 0; background: transparent; font: inherit; font-size: {20 if big else 16}px; font-weight: {600 if val else 400}; color: {INK}"><span style="color: {MUT}; font-size: 15px">{post}</span>{extra}</span></label>'.replace(f'<span style="color: {MUT}; font-size: 15px"></span>','')
def line(a,b,strong=False): return f'<div style="display: flex; justify-content: space-between; gap: 10px; font-size: {18 if strong else 15}px; font-weight: {600 if strong else 400}; color: {INK if strong else MUT}"><span>{a}</span><span style="color: {INK}">{b}</span></div>'
def sheet(inner): return f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="dialog" aria-label="Ventana" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 14px 20px 26px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 16px"><span aria-hidden="true" style="align-self: center; width: 44px; height: 5px; border-radius: 3px; background: #b5c8bf"></span>{inner}</section>'
hint=lambda t,c=MUT: f'<p style="margin: 0; font-size: 14px; line-height: 1.45; color: {c}">{t}</p>'

# 3 Escanear
corner=lambda a:f'<span style="position: absolute; width: 34px; height: 34px; box-sizing: border-box; {a}"></span>'
cam=f'''<div style="position: relative; height: 296px; border-radius: 28px; overflow: hidden; background: radial-gradient(circle at 30% 20%, #5b8778, #21463b 70%, #16332b); box-shadow: 0 12px 28px rgba(20,60,48,0.25)">
<div aria-hidden="true" style="position: absolute; left: 82px; top: 60px; width: 186px; height: 152px; border-radius: 14px; background: linear-gradient(160deg, #ffffff, #e9eef0); box-shadow: 0 16px 30px rgba(0,0,0,0.35); transform: rotate(-4deg); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{bars("7751271021975",92,1.6)}<span style="font-size: 12px; letter-spacing: 2px; color: {INK}">7751271021975</span></div>
<div aria-hidden="true" style="position: absolute; left: 42px; right: 42px; top: 38px; height: 198px">{corner("left: 0; top: 0; border: solid #ffffff; border-width: 4px 0 0 4px; border-radius: 14px 0 0 0")}{corner("right: 0; top: 0; border: solid #ffffff; border-width: 4px 4px 0 0; border-radius: 0 14px 0 0")}{corner("left: 0; bottom: 0; border: solid #ffffff; border-width: 0 0 4px 4px; border-radius: 0 0 0 14px")}{corner("right: 0; bottom: 0; border: solid #ffffff; border-width: 0 4px 4px 0; border-radius: 0 0 14px 0")}<span style="position: absolute; left: 12px; right: 12px; top: 98px; height: 3px; border-radius: 2px; background: #63e6b4; box-shadow: 0 0 14px #63e6b4"></span></div>
<p style="position: absolute; left: 0; right: 0; bottom: 14px; margin: 0; text-align: center; color: #ffffff; font-size: 15px; font-weight: 500">Apunta al código de barras</p></div>'''
screen('Escanear','Escanear',f'''{top("Escanear","Inicio.dc.html",rnd("light","Encender linterna","#"))}
{cam}
<div role="status" style="padding: 10px 14px 10px 10px; border-radius: 20px; background: {GB}; color: #ffffff; display: flex; align-items: center; gap: 12px; box-shadow: 0 10px 22px rgba(10,100,73,0.25)">{pic("leche",56,44)}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px; font-weight: 600">Leche Gloria 400 g</strong><span style="font-size: 14px">S/ 4.50 · quedan 24</span></div><span style="width: 36px; height: 36px; border-radius: 50%; background: #ffffff; display: flex; align-items: center; justify-content: center">{ic("check",20,GRN,2.8)}</span></div>
{h2("En esta venta",'<span style="font-size: 14px; color: '+MUT+'">4 productos</span>')}
{row("gaseosa","Gaseosa 500 ml","3 × S/ 3.00",price("S/ 9.00"))}
{row("baguette","Pan francés","5 × S/ 0.30",price("S/ 1.50"))}''',gap=14,over=foot(btn("Ver venta · S/ 17.00","Carrito.dc.html")))

# 5 Carrito
def crow(i,n,sub,q): return f'<div style="{CARD}; padding: 9px 12px 9px 9px; display: flex; align-items: center; gap: 12px">{pic(i,64,50)}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{n}</strong><span style="font-size: 13px; color: {MUT}">{sub[0]}</span><strong style="display: block; font-size: 16px; font-weight: 600">{sub[1]}</strong></div>{q}</div>'
kg=f'<a href="Peso.dc.html" aria-label="Cambiar el peso de la papa" style="min-height: 44px; padding: 0 14px; border-radius: 22px; background: rgba(255,255,255,0.9); color: {GRN}; font-size: 15px; font-weight: 600; text-decoration: none; display: flex; align-items: center; gap: 6px; white-space: nowrap">0.571 kg {ic("edit",16,GRN)}</a>'
items=crow("leche","Leche Gloria 400 g",("S/ 4.50 c/u","S/ 4.50"),stepper(1,"leche"))+crow("gaseosa","Gaseosa 500 ml",("S/ 3.00 c/u","S/ 9.00"),stepper(3,"gaseosa"))+crow("papa","Papa amarilla",("S/ 3.50 /kg","S/ 2.00"),kg)+crow("baguette","Pan francés",("S/ 0.30 c/u","S/ 1.50"),stepper(5,"pan"))
tot=lambda: f'<div style="{CARD}; padding: 14px 18px; display: flex; align-items: center; justify-content: space-between"><span style="font-size: 16px; font-weight: 500">Total</span><strong style="font-size: 30px; line-height: 1.2; font-weight: 700">S/ 17.00</strong></div>'
screen('Carrito','Venta actual',f'''{top("Venta actual","Escanear.dc.html",f'<a href="Inicio.dc.html" style="color: {RED}; font-size: 15px; font-weight: 600; text-decoration: none; min-height: 44px; display: flex; align-items: center">Vaciar</a>')}
{items}
{ghost("Agregar otro producto","Inicio.dc.html","plus")}''',gap=11,over=foot(tot()+btn("Cobrar","Cobrar.dc.html")))

# 4 Peso
inner=f'''<div style="display: flex; align-items: center; gap: 14px">{pic("papa",72,56)}<div style="flex: 1"><h2 style="margin: 0; font-size: 21px; font-weight: 600">Papa amarilla</h2><span style="font-size: 15px; color: {MUT}">S/ 3.50 por kilo</span></div>{rnd("close","Cerrar","Carrito.dc.html")}</div>
{seg(["Por peso","Por monto"],1)}
<div style="{CARD}; padding: 18px; display: flex; flex-direction: column; align-items: center; gap: 2px"><span style="font-size: 15px; color: {MUT}">«Dame 2 soles de papa»</span><strong style="font-size: 46px; line-height: 1.2; font-weight: 700">S/ 2.00</strong><span style="font-size: 17px; font-weight: 600; color: {GRN}">Pesa 0.571 kg</span></div>
{chips(["S/ 1","S/ 2","S/ 3","S/ 5","S/ 10"],1)}
{btn("Agregar a la venta","Carrito.dc.html")}'''
screen('Peso','Por kilo o monto',f'''{top("Venta actual","Escanear.dc.html")}{crow("leche","Leche Gloria 400 g",("S/ 4.50 c/u","S/ 4.50"),stepper(1,"leche"))}{crow("gaseosa","Gaseosa 500 ml",("S/ 3.00 c/u","S/ 9.00"),stepper(3,"gaseosa"))}{crow("baguette","Pan francés",("S/ 0.30 c/u","S/ 1.50"),stepper(5,"pan"))}''',gap=11,over=sheet(inner))

INI={"mujer":("C","#cfe9de","#0a5a41"),"hombre":("J","#fbdcc6","#7d3a12"),"joven":("M","#dfe3f3","#34406f"),"chica":("L","#f8ecc4","#694a05")}
def av(i,s=52):
    l,b,c=INI[i]; return f'<span aria-hidden="true" style="width: {s}px; height: {s}px; flex: none; border-radius: 50%; background: {b}; color: {c}; font-size: {round(s*.42)}px; font-weight: 600; display: flex; align-items: center; justify-content: center">{l}</span>'
# 6 Cobrar / 7 Fiar
def method(i,n,sub,on,href='#'):
    r=f'<span aria-hidden="true" style="width: 26px; height: 26px; flex: none; box-sizing: border-box; border-radius: 50%; {"background: "+GRN if on else "border: 2px solid #8fa59b"}; display: flex; align-items: center; justify-content: center">{ic("check",15,"#ffffff",3.4) if on else ""}</span>'
    return f'<a href="{href}"{" aria-current=\"true\"" if on else ""} style="min-height: 56px; box-sizing: border-box; padding: 6px 14px 6px 8px; border-radius: 16px; background: {"#ffffff" if on else "transparent"}; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 12px"><span style="width: 44px; height: 44px; display: flex; align-items: center; justify-content: center">{im(i,36)}</span><span style="flex: 1; font-size: 16px; font-weight: {600 if on else 500}">{n}<span style="display: block; font-size: 13px; font-weight: 400; color: {MUT}">{sub}</span></span>{r}</a>'
def methods(k): return f'<div style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{method("billete","Efectivo","Calcula el vuelto",k==0,"Cobrar.dc.html")}{method("celular","Yape / Plin","Pago con el celular",k==1)}{method("tarjeta","Tarjeta","Débito o crédito",k==2)}{method("libreta","Fiado","Se anota en su cuenta",k==3,"Fiar.dc.html")}</div>'
topay=f'<div style="display: flex; align-items: baseline; justify-content: space-between; padding: 0 4px"><span style="font-size: 16px; color: {MUT}">Total a cobrar</span><strong style="font-size: 34px; line-height: 1.2; font-weight: 700">S/ 17.00</strong></div>'
screen('Cobrar','Cobrar',f'''{top("Cobrar","Carrito.dc.html")}{topay}{h2("¿Cómo paga?")}{methods(0)}
{h2("¿Con cuánto paga?")}{chips(["Justo","S/ 20","S/ 50","S/ 100"],1)}''',gap=13,over=foot(f'<div role="status" style="padding: 14px 18px; border-radius: 20px; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; display: flex; align-items: center; justify-content: space-between"><span style="font-size: 17px; font-weight: 500">Vuelto</span><strong style="font-size: 32px; line-height: 1.2; font-weight: 700; color: {GRN}">S/ 3.00</strong></div>'+btn("Confirmar venta","Listo.dc.html")))
def cust(i,n,sub,on): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 60px; padding: 6px 14px 6px 8px; border: 0; border-radius: 16px; background: {"#ffffff" if on else "transparent"}; color: {INK}; font: inherit; text-align: left; cursor: pointer; display: flex; align-items: center; gap: 12px">{av(i,46)}<span style="flex: 1; font-size: 16px; font-weight: 600">{n}<span style="display: block; font-size: 13px; font-weight: 400; color: {MUT}">{sub}</span></span><span aria-hidden="true" style="width: 26px; height: 26px; box-sizing: border-box; border-radius: 50%; {"background: "+GRN if on else "border: 2px solid #8fa59b"}; display: flex; align-items: center; justify-content: center">{ic("check",15,"#ffffff",3.4) if on else ""}</span></button>'
screen('Fiar','Fiar',f'''{top("Cobrar","Carrito.dc.html")}{topay}{h2("¿Cómo paga?")}{methods(3)}{h2("¿A quién le fías?",more("+ Cliente nuevo","#"))}
<div style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{cust("mujer","Sra. Carmen","Ya debe S/ 12.50",True)}{cust("hombre","Don Julio","Ya debe S/ 8.50",False)}{cust("chica","Lucía","Sin deuda",False)}</div>''',gap=12,over=foot(btn("Fiar S/ 17.00 a Sra. Carmen","Cliente.dc.html",st="font-size: 16px")))

# 8 Listo
screen('Listo','Venta lista',f'''<div style="display: flex; flex-direction: column; align-items: center; gap: 12px; padding-top: 40px"><div style="width: 112px; height: 112px; border-radius: 50%; background: rgba(255,255,255,0.6); display: flex; align-items: center; justify-content: center"><div style="width: 80px; height: 80px; border-radius: 50%; background: {GB}; box-shadow: 0 12px 24px rgba(10,100,73,0.3); display: flex; align-items: center; justify-content: center">{ic("check",42,"#ffffff",2.8)}</div></div><h1 style="margin: 4px 0 0; font-size: 28px; font-weight: 700">Venta registrada</h1></div>
<div style="{CARD}; border-radius: 26px; padding: 20px; display: flex; flex-direction: column; align-items: center; gap: 0"><span style="font-size: 16px; color: {MUT}">Dale de vuelto</span><strong style="font-size: 56px; line-height: 1.2; font-weight: 700; color: {GRN}">S/ 3.00</strong></div>
<div style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; gap: 9px">{line("4 productos","S/ 17.00")}{line("Pagó en efectivo","S/ 20.00")}{line("Hora","10:42 a. m.")}</div>''',gap=18,over=foot(btn("Nueva venta","Escanear.dc.html")+ghost("Enviar detalle por WhatsApp","#","chat")+f'<a href="#" style="min-height: 44px; display: flex; align-items: center; justify-content: center; color: {RED}; font-size: 15px; font-weight: 600; text-decoration: none">Anular venta</a>'))

# 9 Productos
R=lambda i,n,s,p,c=MUT,h='Producto.dc.html': row(i,n,s,price(p),h,c)
screen('Productos','Productos',f'''<header style="display: flex; align-items: center; justify-content: space-between"><h1 style="margin: 0; font-size: 26px; font-weight: 700">Productos</h1><div style="display: flex; gap: 8px">{rnd("tag","Etiquetas","Etiquetas.dc.html")}<a href="ProductoNuevo.dc.html" aria-label="Agregar producto" style="width: 46px; height: 46px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("plus",22,"#ffffff",2.4)}</a></div></header>
{search("Buscar por nombre o código")}{chips(["Todos","Se acaban · 2","Por vencer · 2"])}
{R("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)}{R("lata","Salsa de tomate 160 g","Quedan 9","S/ 2.80")}{R("galleta","Galletas Soda x 6","Quedan 15","S/ 3.50")}{R("gaseosa","Gaseosa 500 ml","Solo quedan 2","S/ 3.00",RED)}{R("leche","Leche Gloria 400 g","Quedan 24","S/ 4.50")}{R("baguette","Pan francés","Quedan 46","S/ 0.30")}''',active='Productos',gap=11)

# 10 Producto
def prod(): return f'''<div style="position: relative; margin: -26px -20px 0; padding: 26px 20px 0; height: 268px; box-sizing: border-box; background: linear-gradient(170deg, rgba(255,255,255,0), rgba(255,255,255,0.55)); border-radius: 0 0 36px 36px"><div style="display: flex; justify-content: space-between">{rnd("back","Volver","Productos.dc.html")}{rnd("edit","Editar producto","ProductoNuevo.dc.html")}</div><div aria-hidden="true">{im("hoja",60,"position: absolute; left: 70px; top: 70px; transform: rotate(-30deg); opacity: 0.8")}{im("hoja",60,"position: absolute; right: 66px; top: 160px; transform: rotate(50deg); opacity: 0.8")}{im("baguette",196,"position: absolute; left: 97px; top: 52px; filter: drop-shadow(0 18px 16px rgba(90,60,30,0.22))")}</div></div>
<div style="display: flex; align-items: flex-end; justify-content: space-between; gap: 10px"><div><h1 style="margin: 0; font-size: 25px; line-height: 1.25; font-weight: 700">Pan francés</h1><span style="font-size: 15px; color: {MUT}">Se vende por unidad</span></div><strong style="font-size: 30px; line-height: 1.2; font-weight: 700">S/ 0.30</strong></div>
<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">{"".join(f'<div style="{CARD}; padding: 12px 6px; text-align: center"><strong style="display: block; font-size: 20px; line-height: 1.3; font-weight: 700; color: {c}">{a}</strong><span style="font-size: 13px; color: {MUT}">{b}</span></div>' for a,b,c in [("46","en stock",INK),("S/ 0.20","te cuesta",INK),("S/ 0.10","ganas c/u",GRN)])}</div>'''
screen('Producto','Detalle del producto',f'''{prod()}
<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px">{btn("Llegó más","Llego.dc.html",False,"font-size: 16px","truck")}{ghost("Corregir","#","edit","min-height: 56px; border-radius: 28px")}</div>
<div style="{CARD}; padding: 14px 16px; display: flex; flex-direction: column; align-items: center; gap: 8px">{bars("2000000000015",62,2.2)}<span style="font-size: 14px; letter-spacing: 2.5px">2000000000015</span><span style="font-size: 13px; color: {MUT}">Código creado por la app</span></div>
{ghost("Imprimir etiqueta","Etiquetas.dc.html","tag")}''',active='Productos',gap=14)

# 11 ProductoNuevo
screen('ProductoNuevo','Producto nuevo',f'''{top("Producto nuevo","Productos.dc.html")}
<button type="button" style="{CARD}; min-height: 104px; border: 1.5px dashed {GRN}; font: inherit; color: {GRN}; font-size: 15px; font-weight: 600; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: 12px">{ic("cam",28,GRN)}Tomar foto (opcional)</button>
{field("Código de barras","",ph="Escanea o escribe",extra=f'<a href="Escanear.dc.html" aria-label="Escanear código" style="width: 44px; height: 44px; flex: none; border-radius: 13px; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("scan",22,"#ffffff")}</a>')}
<div style="margin-top: -4px">{hint("¿No tiene código? Déjalo vacío y la app crea uno.")}</div>
{field("Nombre","Huevo suelto")}
{seg(["Por unidad","Por kilo"])}
<div style="display: flex; gap: 12px">{field("Precio de venta","0.70","S/")}{field("Te costó","0.55","S/")}</div>
<div style="margin-top: -4px">{hint("Ganas S/ 0.15 por unidad.",GRN)}</div>
{field("¿Cuántos tienes ahora?","60",post="unidades")}''',gap=13,over=foot(btn("Guardar producto","Producto.dc.html")))

# 12 Llego
inner=f'''<div style="display: flex; align-items: center; gap: 14px">{pic("baguette",64,50)}<div style="flex: 1"><h2 style="margin: 0; font-size: 21px; font-weight: 600">Llegó mercadería</h2><span style="font-size: 15px; color: {MUT}">Pan francés · hay 46</span></div>{rnd("close","Cerrar","Producto.dc.html")}</div>
{field("¿Cuánto llegó?","50",post="unidades",big=True)}{field("¿Cuánto pagaste por todo? (opcional)","10.00","S/",big=True)}
<div style="padding: 12px 16px; border-radius: 16px; background: #d6eee4">{hint("Cada uno te costó S/ 0.20 y ganas S/ 0.10.",INK)}</div>
{field("Precio de venta","0.30","S/",big=True)}{btn("Sumar 50 al stock","Producto.dc.html")}'''
screen('Llego','Llegó mercadería',prod(),gap=14,over=sheet(inner))

# 13 Etiquetas
lab=lambda n,p,c:f'<div style="padding: 9px 6px 7px; border-radius: 10px; background: #ffffff; display: flex; flex-direction: column; align-items: center; gap: 1px"><span style="font-size: 12px; font-weight: 600">{n}</span><strong style="font-size: 17px; line-height: 1.2; font-weight: 700">{p}</strong>{bars(c,30,1.35)}<span style="font-size: 12px; letter-spacing: 1px">{c}</span></div>'
E=lambda i,n,p,q: f'<div style="{CARD}; padding: 8px 12px 8px 8px; display: flex; align-items: center; gap: 12px">{pic(i,52,40)}<div style="flex: 1"><strong style="display: block; font-size: 15px; font-weight: 600">{n}</strong><span style="font-size: 13px; color: {MUT}">{p}</span></div>{stepper(q,"etiquetas de "+n)}</div>'
screen('Etiquetas','Etiquetas',f'''{top("Etiquetas","Productos.dc.html")}{hint("Elige cuántas quieres. Se crea un PDF para imprimir en casa o en una librería.")}
<div style="padding: 12px; border-radius: 20px; background: rgba(11,110,80,0.14); display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px">{lab("Pan francés","S/ 0.30","2000000000015")}{lab("Huevo suelto","S/ 0.70","2000000000022")}</div>
{seg(["Hoja A4","Carta","Etiquetera"])}
{h2("Códigos creados por la app")}
{E("baguette","Pan francés","S/ 0.30",12)}{E("huevo","Huevo suelto","S/ 0.70",8)}{E("papa","Papa amarilla","S/ 3.50 /kg",4)}{E("queso","Queso fresco","S/ 22.00 /kg",0)}''',gap=12,over=foot(btn("Crear 24 etiquetas","#")))

# 14 Fiados

F=lambda i,n,sub,p: f'<a href="Cliente.dc.html" style="{CARD}; padding: 10px 14px 10px 10px; display: flex; align-items: center; gap: 12px; color: {INK}; text-decoration: none">{av(i)}<span style="flex: 1; font-size: 16px; font-weight: 600">{n}<span style="display: block; font-size: 13px; font-weight: 400; color: {MUT}">{sub}</span></span>{p}{ic("next",18,MUT)}</a>'
hero=lambda a,b,i:f'<section style="position: relative; height: 128px; box-sizing: border-box; padding: 22px 20px; border-radius: 24px; overflow: hidden; background: linear-gradient(115deg, #cdeadf 0%, #e9f2ea 55%, #fbe0cd 100%); border: 1px solid #ffffff; box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><p style="margin: 0; font-size: 15px">{a}</p><p style="margin: 0; font-size: 38px; line-height: 1.25; font-weight: 700">{b}</p>{im(i,104,"position: absolute; right: 16px; top: 13px")}</section>'
ok=f'<span style="padding: 4px 11px; border-radius: 13px; background: #d6eee4; color: #095a41; font-size: 13px; font-weight: 600">Al día</span>'
screen('Fiados','Fiados',f'''<header style="display: flex; align-items: center; justify-content: space-between"><h1 style="margin: 0; font-size: 26px; font-weight: 700">Fiados</h1><a href="#" aria-label="Agregar cliente" style="width: 46px; height: 46px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("plus",22,"#ffffff",2.4)}</a></header>
{hero("Te deben en total","S/ 46.20","libreta")}{search("Buscar cliente")}{h2("Clientes")}
{F("mujer","Sra. Carmen","Última vez: hoy",price("S/ 29.50",RED))}{F("hombre","Don Julio","Última vez: ayer",price("S/ 8.50",RED))}{F("joven","Marco","Hace 5 días",price("S/ 8.20",RED))}{F("chica","Lucía","No debe nada",ok)}''',active='Fiados',gap=13)

# 15 Cliente
M=lambda t,s,p,c,i: f'<div style="padding: 11px 4px; display: flex; align-items: center; gap: 12px"><span style="width: 40px; height: 40px; border-radius: 50%; background: {"#d6eee4" if i=="check" else "#fbe3d6"}; display: flex; align-items: center; justify-content: center">{ic(i,19,GRN if i=="check" else RED,2.2)}</span><span style="flex: 1; font-size: 15px; font-weight: 600">{t}<span style="display: block; font-size: 13px; font-weight: 400; color: {MUT}">{s}</span></span>{price(p,c)}</div>'
screen('Cliente','Cuenta del cliente',f'''{top("Cuenta","Fiados.dc.html",rnd("edit","Editar cliente","#"))}
<div style="{CARD}; border-radius: 26px; padding: 18px; display: flex; flex-direction: column; align-items: center; gap: 2px">{av("mujer",78)}<strong style="margin-top: 6px; font-size: 20px; font-weight: 600">Sra. Carmen</strong><span style="font-size: 15px; color: {MUT}">Te debe</span><strong style="font-size: 42px; line-height: 1.2; font-weight: 700">S/ 29.50</strong></div>
{btn("Registrar pago","#")}{ghost("Recordar por WhatsApp","#","chat")}
{h2("Movimientos")}
<div style="{CARD}; padding: 4px 14px">{M("Se llevó fiado","Hoy, 10:42 a. m.","S/ 17.00",INK,"cart")}{M("Pagó en efectivo","Ayer, 6:15 p. m.","− S/ 10.00",GRN,"check")}{M("Se llevó fiado","18 dic., 9:30 a. m.","S/ 22.50",INK,"cart")}</div>''',active='Fiados',gap=13)

# 16 Resumen
days=[("mié",61.2),("jue",50.4),("vie",79.8),("sáb",87.5),("dom",54),("lun",76.3),("hoy",57.5)]
chart=''.join(f'<div style="display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 6px"><div style="width: 24px; height: {round(v)}px; border-radius: 6px 6px 0 0; background: {GRN if d=="hoy" else "#9fcfbb"}"></div><span style="font-size: 12px; font-weight: {600 if d=="hoy" else 400}; color: {INK if d=="hoy" else MUT}">{d}</span></div>' for d,v in days)
T=lambda i,n,s,p: f'<div style="padding: 5px 0; display: flex; align-items: center; gap: 12px">{im(i,36)}<span style="flex: 1; font-size: 15px; font-weight: 500">{n} <span style="font-size: 13px; color: {MUT}">· {s}</span></span>{price(p)}</div>'
screen('Resumen','Resumen',f'''<header style="display: flex; align-items: center; justify-content: space-between"><h1 style="margin: 0; font-size: 26px; font-weight: 700">Resumen</h1>{rnd("gear","Ajustes","Ajustes.dc.html")}</header>
{seg(["Hoy","7 días","Este mes"])}{hero("Vendiste","S/ 57.50","monedas")}
<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">{"".join(f'<div style="{CARD}; padding: 11px 6px; text-align: center"><strong style="display: block; font-size: 18px; line-height: 1.3; font-weight: 700; color: {c}">{a}</strong><span style="font-size: 13px; color: {MUT}">{b}</span></div>' for a,b,c in [("S/ 14.25","ganancia",GRN),("5","ventas",INK),("S/ 24.70","en efectivo",INK)])}</div>
<div style="{CARD}; padding: 13px 14px 11px"><h2 style="margin: 0 0 8px; font-size: 15px; font-weight: 600">Últimos 7 días</h2><div role="img" aria-label="Ventas por día: miércoles 61.20, jueves 50.40, viernes 79.80, sábado 87.50, domingo 54.00, lunes 76.30, hoy 57.50 soles" style="height: 112px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr))">{chart}</div></div>
<div style="{CARD}; padding: 12px 16px 9px"><h2 style="margin: 0 0 4px; font-size: 15px; font-weight: 600">Lo que más vendiste</h2>{T("leche","Leche Gloria","5","S/ 22.50")}{T("lata","Salsa de tomate","3","S/ 8.40")}{T("gaseosa","Gaseosa","2","S/ 6.00")}</div>''',active='Resumen',gap=11)

# 17 Avisos
W2=lambda i,n,s,c,b: row(i,n,s,b,'Producto.dc.html',c)
tagb=lambda t,bg,c:f'<span style="padding: 5px 11px; border-radius: 13px; background: {bg}; color: {c}; font-size: 13px; font-weight: 600; white-space: nowrap">{t}</span>'
screen('Avisos','Avisos y compras',f'''{top("Avisos","Inicio.dc.html")}
{h2("Se están acabando")}{W2("arroz","Arroz Costeño 1 kg","Stock: 0",RED,tagb("Agotado","#fbe0d6","#94280f"))}{W2("gaseosa","Gaseosa 500 ml","Stock: 2",MUT,tagb("Quedan 2","#fdebcf","#7a4a06"))}
{ghost("Enviar lista de compras","#","share")}
<div style="height: 4px"></div>
{h2("Vencimientos")}{W2("jugo","Jugo de manzana 1 L","Sácalo de la venta",RED,tagb("Venció ayer","#fbe0d6","#94280f"))}{W2("queso","Queso fresco","Ofrécelo primero",MUT,tagb("En 3 días","#fdebcf","#7a4a06"))}
<div style="margin-top: 6px; {CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{im("calendario",46)}<div style="flex: 1">{hint("Pon la fecha de vencimiento al registrar un producto y la app te avisa 15 días antes.",INK)}</div></div>''',active='Inicio',gap=12)

# 18 Ajustes
O=lambda i,t,s,r='': f'<a href="#" style="min-height: 62px; box-sizing: border-box; padding: 8px 6px; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 14px"><span style="width: 44px; height: 44px; flex: none; border-radius: 14px; background: #ffffff; display: flex; align-items: center; justify-content: center">{im(i,32)}</span><span style="flex: 1; font-size: 16px; font-weight: 600">{t}<span style="display: block; font-size: 13px; font-weight: 400; color: {MUT}">{s}</span></span>{r or ic("next",18,MUT)}</a>'
tg=f'<span aria-hidden="true" style="width: 50px; height: 30px; box-sizing: border-box; padding: 3px; border-radius: 15px; background: {GRN}; display: flex; justify-content: flex-end"><span style="width: 24px; height: 24px; border-radius: 50%; background: #ffffff"></span></span>'
screen('Ajustes','Ajustes',f'''{top("Ajustes","Resumen.dc.html")}
<section style="border-radius: 24px; padding: 18px; box-sizing: border-box; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px"><span style="width: 50px; height: 50px; flex: none; border-radius: 50%; background: rgba(255,255,255,0.8); display: flex; align-items: center; justify-content: center">{ic("save",26,GRN)}</span><div><h2 style="margin: 0; font-size: 18px; font-weight: 600">Copia de respaldo</h2><span style="font-size: 14px; color: {INK}">Última: hace 2 días</span></div></div>{hint("Tus datos viven en este celular. Guarda una copia cada semana en WhatsApp o Google Drive.",INK)}{btn("Crear copia ahora","#")}</section>
{ghost("Restaurar una copia","#")}
<div style="{CARD}; padding: 6px 12px">{O("tienda","Bodega Rosita","Nombre de tu bodega")}{O("monedas","Perú (S/)","País y moneda")}{O("celular","Nombres automáticos","Los busca en internet",tg)}{O("impresora","Tamaño de etiquetas","Hoja A4")}</div>''',active='Resumen',gap=14)
