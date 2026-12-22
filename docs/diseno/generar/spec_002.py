"""Spec 002: bienvenida corregida, registro e ingreso. Por revisar por el usuario."""
from kit import *
from aprobadas import basket as canasta, field, hint
leaf='<div aria-hidden="true">'+im("hoja",58,"position: absolute; right: 18px; top: 92px; transform: rotate(32deg); opacity: 0.7")+'</div>'
def pin(n,label,hid):
    cell=lambda i:f'<span style="flex: 1; height: 54px; border-radius: 14px; background: rgba(255,255,255,0.92); border: {"2px solid "+GRN if i==n and n<6 else "1px solid #ffffff"}; box-sizing: border-box; display: flex; align-items: center; justify-content: center">{f"<span style=\"width: 13px; height: 13px; border-radius: 50%; background: {INK}\"></span>" if i<n else ""}</span>'
    return f'<div role="group" aria-label="{label}" style="display: flex; flex-direction: column; gap: 6px"><span style="font-size: 14px; font-weight: 500">{label}</span><div style="display: flex; gap: 8px">{"".join(cell(i) for i in range(6))}</div>{hid}</div>'
link=lambda t,h,st="":f'<a href="{h}" style="min-height: 48px; display: flex; align-items: center; justify-content: center; gap: 6px; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none; {st}">{t}</a>'
basket=canasta.replace('top: 402px','top: 398px')
screen('MainB','Bienvenida',f'''<div style="width: 56px; height: 56px; border-radius: 50%; background: rgba(255,255,255,0.75); display: flex; align-items: center; justify-content: center">{ic("scan",27,GRN,2)}</div>
<h1 style="margin: 14px 0 0; font-size: 39px; line-height: 1.14; font-weight: 700; letter-spacing: -0.5px"><span style="color: {GRN}">Tu bodega,</span><br>en tu celular</h1>
<p style="margin: 0; max-width: 300px; font-size: 17px; line-height: 1.5; color: {MUT}">Escanea, vende y lleva la cuenta de tu stock y tus fiados.</p>
<div style="display: flex; align-items: center; gap: 14px; margin-top: 4px">{btn("Empezar","Registro.dc.html",st="min-width: 178px")}{link("Ya tengo cuenta","Ingreso.dc.html")}</div>''',over=basket+foot(f'<div style="{CARD}; border-radius: 26px; min-height: 56px; padding: 10px 18px; display: flex; align-items: center; justify-content: center; gap: 10px; font-size: 15px; font-weight: 500">{ic("check",21,GRN,2.4)}<span>Vende aunque se vaya el internet</span></div>'),gap=12)
screen('Registro','Crea tu bodega',f'''{top("Crea tu bodega","MainB.dc.html")}
<div style="padding: 14px 16px; border-radius: 20px; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; display: flex; align-items: center; gap: 14px">{im("tienda",46)}<div><strong style="display: block; font-size: 16px; font-weight: 600">15 días gratis</strong><span style="font-size: 14px; color: {INK}">Sin tarjeta. Pruebas todo.</span></div></div>
{field("Nombre de tu bodega","Bodega Rosita")}
{field("Tu celular","987 654 321",pre="+51")}
<div style="margin-top: -4px">{hint("Con este número entrarás a la app.")}</div>
{pin(6,"Crea un PIN de 6 números","")}
{pin(3,"Repite el PIN",hint("No uses 123456, tu número ni números repetidos."))}''',gap=13,over=foot(btn("Crear mi bodega","Productos.dc.html")+link("Ya tengo cuenta","Ingreso.dc.html","margin: -4px 0 -10px")))
screen('Ingreso','Ingresar',f'''{top("Ingresar","MainB.dc.html")}
<div style="position: relative; display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 12px 0 4px">{im("tienda",112,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.18))")}<h2 style="margin: 0; font-size: 25px; font-weight: 700">Hola de nuevo</h2></div>
{field("Tu celular","987 654 321",pre="+51")}
{pin(4,"Tu PIN","")}
<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; font-weight: 500">El celular o el PIN no son correctos.</div>
<details style="{CARD}; padding: 4px 16px" open><summary style="min-height: 44px; display: flex; align-items: center; gap: 8px; font-size: 16px; font-weight: 600; color: {GRN}; cursor: pointer">¿Olvidaste tu PIN?</summary><p style="margin: 0; padding: 0 0 14px; font-size: 14px; line-height: 1.5; color: {MUT}">Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.</p></details>''',gap=15,over=foot(btn("Ingresar","Productos.dc.html")+link("Crear mi bodega","Registro.dc.html","margin: -4px 0 -10px")))
