"""Spec 003: celular bloqueado, cambiar PIN y ajustes corregidos. Por revisar por el usuario."""
from kit import *
from aprobadas import hint
from spec_002 import pin

SUAVE='background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; box-sizing: border-box'
def aviso(t): return f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; font-weight: 500">{t}</div>'
def circulo(icono,s=50): return f'<span style="width: {s}px; height: {s}px; flex: none; border-radius: 50%; background: rgba(255,255,255,0.8); display: flex; align-items: center; justify-content: center">{ic(icono,s//2+1,GRN)}</span>'

olvido=f'<details style="{CARD}; padding: 4px 16px" open><summary style="min-height: 44px; display: flex; align-items: center; gap: 8px; font-size: 16px; font-weight: 600; color: {GRN}; cursor: pointer">¿Olvidaste tu PIN?</summary><p style="margin: 0; padding: 0 0 14px; font-size: 14px; line-height: 1.5; color: {MUT}">Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.</p></details>'
otro=f'<div style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{pic("celular",48,34)}<p style="margin: 0; font-size: 15px; line-height: 1.45">¿Usas la app en otro celular? Desde ese puedes entrar.</p></div>'

def bloqueado(clave,destacado,abajo):
    screen(clave,'Espera un momento',f'''{top("Ingresar","MainB.dc.html")}
<div style="display: flex; flex-direction: column; align-items: center; gap: 10px; padding: 10px 0 2px; text-align: center">{im("celular",112,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.18))")}<h2 style="margin: 0; font-size: 25px; font-weight: 700">Espera un momento</h2><p style="margin: 0; max-width: 310px; font-size: 16px; line-height: 1.5; color: {MUT}">El PIN se escribió mal varias veces. Por seguridad, hay que esperar.</p></div>
<div role="status" style="{SUAVE}; border-radius: 20px; padding: 18px 20px; text-align: center; font-size: 18px; line-height: 1.4; font-weight: 600; text-wrap: balance">{destacado}</div>
{otro}
{olvido}''',gap=15,over=abajo)
bloqueado('Bloqueado','Podrás probar otra vez en 15&nbsp;minutos.','')
bloqueado('BloqueadoListo','Ya puedes probar otra vez.',foot(btn("Probar de nuevo","Ingreso.dc.html")))

screen('CambiarPin','Cambiar mi PIN',f'''{top("Cambiar mi PIN","AjustesB.dc.html")}
{pin(6,"Tu PIN de ahora","")}
{pin(6,"Tu PIN nuevo",hint("No uses 123456, tu número ni números repetidos."))}
{pin(6,"Repite tu PIN nuevo","")}
<div style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{pic("celular",48,34)}<p style="margin: 0; font-size: 15px; line-height: 1.45">Tus otros celulares tendrán que entrar con el PIN nuevo.</p></div>''',gap=18,over=foot(aviso("Los dos PIN nuevos no son iguales.")+btn("Cambiar mi PIN","AjustesB.dc.html")))

def fila(imagen,titulo,detalle,flecha=None,destino=None):
    dentro=f'{imagen}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px; font-weight: 600">{titulo}</strong><span style="display: block; font-size: 14px; line-height: 1.4; color: {MUT}; text-wrap: balance">{detalle}</span></span>{ic("next",20,INK) if flecha else ""}'
    estilo=f'min-height: 62px; padding: 8px 6px; box-sizing: border-box; display: flex; align-items: center; gap: 14px; color: {INK}; text-decoration: none'
    return f'<a href="{destino}" style="{estilo}">{dentro}</a>' if destino else f'<div style="{estilo}">{dentro}</div>'
def icono(n): return f'<span style="width: 44px; height: 44px; flex: none; border-radius: 14px; background: linear-gradient(145deg, #ffffff, #f6ebe0); display: flex; align-items: center; justify-content: center">{ic(n,23,GRN)}</span>'
screen('AjustesB','Ajustes',f'''{top("Ajustes","Productos.dc.html")}
<section style="{SUAVE}; border-radius: 24px; padding: 18px; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px">{circulo("save")}<h2 style="margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">Tus datos están guardados en internet</h2></div>{hint("Si pierdes o cambias tu celular, entra con tu número y tu PIN.",INK)}</section>
<div style="{CARD}; padding: 6px 12px">{fila(pic("tienda",44,30),"Bodega Rosita","Nombre de tu bodega")}{fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPin.dc.html")}{fila(icono("exit"),"Salir","Para volver necesitas tu celular y tu PIN",False,"MainB.dc.html")}</div>
<div style="padding: 0 6px">{hint("La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.")}</div>''',gap=14)
