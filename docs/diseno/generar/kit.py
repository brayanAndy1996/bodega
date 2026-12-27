"""Piezas del diseño aprobado. Cada pantalla se arma con screen()."""
import os, re
ROOT=os.path.dirname(os.path.abspath(__file__)); W,H=390,844
INK,MUT,GRN,RED='#15332b','#4b6159','#0b6e50','#ab2f1c'
BG='linear-gradient(155deg, #bfe5da 0%, #ddf0e8 30%, #f7f1e8 64%, #fbe0cd 100%)'
GB='linear-gradient(135deg, #0f8060, #0a6449)'
CARD='background: rgba(255,255,255,0.76); border: 1px solid rgba(255,255,255,0.95); box-shadow: 0 8px 22px rgba(31,84,68,0.08); border-radius: 20px; box-sizing: border-box'
P={'back':'M15 5l-7 7 7 7','next':'M9 5l7 7-7 7','arrow':'M5 12h14M13 6l6 6-6 6','search':'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM20.5 20.5 16 16','bell':'M6 16V11a6 6 0 1 1 12 0v5l1.5 2h-15L6 16ZM10 21h4',
'home':'M4 11l8-7 8 7v8a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 19v-8ZM9.5 20.5V14h5v6.5','box':'M3.5 7.5 12 3l8.5 4.5v9L12 21l-8.5-4.5v-9ZM3.5 7.5 12 12l8.5-4.5M12 12v9','book':'M6 3h12a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8.5 3v18M12 8h3.5M12 12h3.5','chart':'M4 20h16M7 16v-4M12 16V6M17 16V9',
'scan':'M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3M7 8v8M10 8v8M13.5 8v8M17 8v8','plus':'M12 5v14M5 12h14','minus':'M5 12h14','close':'M6 6l12 12M18 6 6 18','check':'M4.5 12.5 10 18 20 6.5','cart':'M3 4h2.2l2.3 11.2a1.5 1.5 0 0 0 1.5 1.2h8.4a1.5 1.5 0 0 0 1.5-1.2L20.5 8H6M9.5 20.2h.01M17 20.2h.01',
'edit':'M4 20h4L19.5 8.5l-4-4L4 16v4ZM13 7l4 4','tag':'M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9-9-9ZM7.5 7.5h.01','truck':'M2.5 6h11v10.5h-11zM13.5 10h4l3.5 3.5v3h-7.5M7 19.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4ZM17 19.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4Z','share':'M12 15V3.5M8 7l4-4 4 4M5 12v7a1.5 1.5 0 0 0 1.5 1.5h11A1.5 1.5 0 0 0 19 19v-7','gear':'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.5v5M9 14.5v5','light':'M13 3 5 14h6l-1 7 8-11h-6l1-7Z','cam':'M4 8h3l1.6-2.5h6.8L17 8h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1ZM12 16.5a3.3 3.3 0 1 0 0-6.6 3.3 3.3 0 0 0 0 6.6Z','offline':'M4 13a11 11 0 0 1 4-2.6M20 13a11 11 0 0 0-7-3M7.5 16.5a6.5 6.5 0 0 1 9 0M12 20h.01M4 4l16 16','save':'M7 18a4.5 4.5 0 0 1-.6-8.9A6 6 0 0 1 18 10.5 3.8 3.8 0 0 1 17.5 18M12 20v-7M9 15.5l3-3 3 3','chat':'M4 20l1.3-4A8 8 0 1 1 8.2 19L4 20Z',
'lock':'M6.5 11h11A1.5 1.5 0 0 1 19 12.5v6a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 18.5v-6A1.5 1.5 0 0 1 6.5 11ZM8 11V8a4 4 0 0 1 8 0v3M12 14.5v2','trash':'M4.5 7h15M9.5 7V4.5h5V7M6.5 7l.8 12a1.5 1.5 0 0 0 1.5 1.5h6.4a1.5 1.5 0 0 0 1.5-1.5l.8-12M10 11v5.5M14 11v5.5',
'print':'M7 9V3.5h10V9M7 17.5H5A1.5 1.5 0 0 1 3.5 16v-5.5A1.5 1.5 0 0 1 5 9h14a1.5 1.5 0 0 1 1.5 1.5V16a1.5 1.5 0 0 1-1.5 1.5h-2M7 14h10v7H7zM17 11.7h.01',
'galeria':'M5 4h14a1.5 1.5 0 0 1 1.5 1.5v13A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.5-1.5v-13A1.5 1.5 0 0 1 5 4ZM3.5 16.5l4.5-4.5 4 4 3-3 5.5 5.5M15.5 9h.01',
'phone':'M8 3h8a1.5 1.5 0 0 1 1.5 1.5v15A1.5 1.5 0 0 1 16 21H8a1.5 1.5 0 0 1-1.5-1.5v-15A1.5 1.5 0 0 1 8 3ZM11 18h2',
'eye':'M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12ZM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z','exit':'M10 4H6a1.5 1.5 0 0 0-1.5 1.5v13A1.5 1.5 0 0 0 6 20h4M15 8l4 4-4 4M19 12H9.5'}
def ic(n,s=22,c='currentColor',w=1.9): return f'<svg width="{s}" height="{s}" viewBox="0 0 24 24" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="flex: none"><path d="{P[n]}"></path></svg>'
def im(n,s,st='',alt=''): return f'<img src="../iconos/{n}.webp" alt="{alt}" style="width: {s}px; height: {s}px; flex: none; object-fit: contain; {st}">'
def pic(n,box=60,s=46): return f'<div style="width: {box}px; height: {box}px; flex: none; border-radius: 16px; background: linear-gradient(145deg, #ffffff, #f6ebe0); display: flex; align-items: center; justify-content: center">{im(n,s)}</div>'
def btn(label,href,arrow=True,st='',icon=None):
    circ=f'<span style="width: 40px; height: 40px; border-radius: 50%; background: #ffffff; display: flex; align-items: center; justify-content: center">{ic("arrow",20,GRN,2.2)}</span>' if arrow else ''
    return f'<a href="{href}" style="min-height: 56px; box-sizing: border-box; padding: 8px {8 if arrow else 20}px 8px {24 if arrow else 20}px; border-radius: 28px; background: {GB}; box-shadow: 0 10px 22px rgba(10,100,73,0.28); color: #ffffff; font-size: 17px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: {"space-between" if arrow else "center"}; gap: 10px; {st}">{ic(icon,21,"#ffffff") if icon else ""}<span>{label}</span>{circ}</a>'
def ghost(label,href,icon=None,st='',c=GRN): return f'<a href="{href}" style="min-height: 52px; box-sizing: border-box; padding: 8px 16px; border-radius: 26px; background: rgba(255,255,255,0.8); border: 1px solid #ffffff; color: {c}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center; gap: 9px; {st}">{ic(icon,20,c) if icon else ""}<span>{label}</span></a>'
def rnd(icon,label,href,s=46,badge=''):
    b=f'<span style="position: absolute; top: -3px; right: -3px; min-width: 20px; height: 20px; box-sizing: border-box; padding: 0 5px; border-radius: 10px; background: #c2401f; color: #ffffff; font-size: 12px; font-weight: 600; display: flex; align-items: center; justify-content: center">{badge}</span>' if badge else ''
    return f'<a href="{href}" aria-label="{label}" style="position: relative; width: {s}px; height: {s}px; flex: none; border-radius: 50%; background: rgba(255,255,255,0.8); color: {INK}; display: flex; align-items: center; justify-content: center">{ic(icon,21)}{b}</a>'
def top(title,back,right=''):
    return f'<header style="display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 46px">{rnd("back","Volver",back) if back else "<span style=\"width: 46px\"></span>"}<h1 style="margin: 0; font-size: 20px; font-weight: 600; text-align: center">{title}</h1>{right or "<span style=\"width: 46px\"></span>"}</header>'
def h2(t,extra=''): return f'<div style="display: flex; align-items: baseline; justify-content: space-between; gap: 10px"><h2 style="margin: 0; font-size: 17px; font-weight: 600">{t}</h2>{extra}</div>'
def more(t,href): return f'<a href="{href}" style="color: {GRN}; font-size: 14px; font-weight: 600; text-decoration: none; padding: 6px 0">{t}</a>'
def search(ph='Buscar producto'):
    return f'<label style="{CARD}; border-radius: 26px; height: 52px; padding: 0 18px; display: flex; align-items: center; gap: 10px; color: {MUT}">{ic("search",21)}<input type="text" aria-label="{ph}" placeholder="{ph}" style="flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; font: inherit; font-size: 16px; color: {INK}"></label>'
def stepper(q,name):
    b=lambda i,l:f'<button type="button" aria-label="{l} {name}" style="width: 44px; height: 44px; border: 0; background: transparent; color: {GRN}; display: flex; align-items: center; justify-content: center; cursor: pointer">{ic(i,18,GRN,2.4)}</button>'
    return f'<div style="display: flex; align-items: center; border-radius: 22px; background: rgba(255,255,255,0.9); margin: 0 -6px 0 0">{b("minus","Quitar")}<span style="min-width: 22px; text-align: center; font-size: 16px; font-weight: 600">{q}</span>{b("plus","Agregar")}</div>'
TABS=[('Inicio','home','Inicio'),('Productos','box','Productos'),None,('Fiados','book','Fiados'),('Resumen','chart','Resumen')]
def nav(active):
    out=''
    for t in TABS:
        if t is None:
            out+=f'<a href="Escanear.dc.html" aria-label="Escanear" style="justify-self: center; margin-top: -30px; width: 68px; height: 68px; border-radius: 50%; background: {GB}; border: 5px solid #ffffff; box-sizing: border-box; box-shadow: 0 10px 22px rgba(10,100,73,0.35); display: flex; align-items: center; justify-content: center">{ic("scan",29,"#ffffff",2)}</a>'; continue
        l,i,f=t; on=l==active; c=GRN if on else MUT
        out+=f'<a href="{f}.dc.html"{" aria-current=\"page\"" if on else ""} style="min-height: 56px; color: {c}; font-size: 12px; font-weight: {600 if on else 500}; text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{ic(i,24,c,2.2 if on else 1.8)}<span>{l}</span></a>'
    return f'<nav aria-label="Secciones" style="position: absolute; left: 0; right: 0; bottom: 0; height: 82px; box-sizing: border-box; padding: 8px 10px 12px; border-radius: 28px 28px 0 0; background: rgba(255,255,255,0.93); box-shadow: 0 -8px 24px rgba(31,84,68,0.09); display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); align-items: center">{out}</nav>'
def foot(inner,navh=0): return f'<div style="position: absolute; left: 20px; right: 20px; bottom: {navh+20}px; display: flex; flex-direction: column; gap: 12px">{inner}</div>'
S={}
# Clave de la pantalla → nombre del archivo. Una pantalla nueva se agrega aquí.
NOMBRES={
    'Main': '01-bienvenida',
    'Inicio': '02-inicio',
    'Escanear': '03-escanear',
    'Peso': '04-por-kilo-o-monto',
    'Carrito': '05-venta-actual',
    'Cobrar': '06-cobrar',
    'Fiar': '07-fiar',
    'Listo': '08-venta-lista',
    'Productos': '09-productos',
    'Producto': '10-detalle-producto',
    'ProductoNuevo': '11-producto-nuevo',
    'Llego': '12-llego-mercaderia',
    'Etiquetas': '13-etiquetas',
    'Fiados': '14-fiados',
    'Cliente': '15-cuenta-cliente',
    'Resumen': '16-resumen',
    'Avisos': '17-avisos',
    'Ajustes': '18-ajustes',
    'MainB': '01b-bienvenida',
    'Registro': '19-registro',
    'Ingreso': '20-ingreso',
    'AjustesB': '18b-ajustes',
    'Bloqueado': '21-celular-bloqueado',
    'BloqueadoListo': '21-celular-bloqueado-listo',
    'CambiarPin': '22-cambiar-pin',
    'EscanearB': '03b-escanear-encontrado',
    'EscanearNoExiste': '03b-escanear-no-existe',
    'EscanearSinPermiso': '03b-escanear-sin-permiso',
    'EscanearEscribir': '03b-escanear-escribir',
    'ProductosB': '09b-productos',
    'ProductosVacia': '09b-productos-vacia',
    'ProductosSinInternet': '09b-productos-sin-internet',
    'ProductoB': '10b-detalle-producto',
    'ProductoNuevoB': '11b-producto-nuevo',
    'ProductoRepetido': '11b-producto-nuevo-repetido',
    'ProductosC': '09c-productos',
    'EscanearC': '03c-escanear',
    'ProductoC': '10c-detalle',
    'ProductoPierde': '10c-detalle-perdiendo',
    'ProductoSinContar': '10c-detalle-sin-contar',
    'ProductoNuevoC': '11c-producto-nuevo',
    'EditarAKilo': '11c-editar-a-kilo',
    'LlegoC': '12c-llego',
    'LlegoSinInternet': '12c-llego-sin-internet',
    'Corregir': '23-corregir',
    'CorregirCambiado': '23-corregir-cambiado',
    'Contar': '23-contar',
    'InicioB': '02b-inicio',
    'InicioVacio': '02b-inicio-sin-venta',
    'InicioBuscando': '02b-inicio-buscando',
    'InicioPregunta': '02b-inicio-pregunta',
    'EscanearD': '03d-escanear',
    'EscanearSinStock': '03d-escanear-sin-stock',
    'EscanearNuevo': '03d-escanear-no-existe',
    'EscanearKilo': '03d-escanear-por-kilo',
    'VentaB': '05b-venta-actual',
    'VentaVaciar': '05b-venta-actual-vaciar',
    'CobrarB': '06b-cobrar',
    'CobrarRedondeo': '06b-cobrar-redondeo',
    'CobrarFalta': '06b-cobrar-falta',
    'ListoB': '08b-venta-lista',
    'ListoSinInternet': '08b-venta-lista-sin-internet',
    'ProductosD': '09d-productos',
    'ProductoD': '10d-detalle',
    'PorEnviar': '24-por-enviar',
    'PorEnviarAbierta': '24-por-enviar-sin-conexion',
    'PorEnviarVacia': '24-por-enviar-vacia',
    'InicioC': '02c-inicio-por-enviar',
    'InicioDosDias': '02c-inicio-dos-dias',
    'InicioTresDias': '02c-inicio-tres-dias',
    'InicioReloj': '02c-inicio-reloj',
    'EscanearTresDias': '03e-escanear-tres-dias',
    'ListoC': '08c-venta-lista-sin-internet',
    'ProductosE': '09e-productos-sin-internet',
    'ProductoNuevoD': '11d-producto-nuevo-sin-internet',
    'AjustesC': '18c-ajustes-por-enviar',
    'CambiarPinB': '22b-cambiar-pin-sin-internet',
    'InicioD': '02d-inicio',
    'PorMonto': '04b-por-monto',
    'PorPeso': '04b-por-peso',
    'PorPesoDuda': '04b-por-peso-gramos-o-kilos',
    'PorPesoAviso': '04b-por-peso-aviso',
    'PorPesoCambiar': '04b-por-peso-cambiar',
    'OtroMonto': '04c-otro-monto',
    'EscanearF': '03f-escanear-por-kilo',
    'VentaC': '05c-venta-actual',
    'Ventas': '25-ventas',
    'VentasAyer': '25-ventas-ayer',
    'VentasSinInternet': '25-ventas-sin-internet',
    'VentasVacia': '25-ventas-vacia',
    'Venta': '26-venta',
    'VentaPregunta': '26-venta-pregunta',
    'VentaPreguntaAyer': '26-venta-pregunta-de-ayer',
    'VentaAnulada': '26-venta-recien-anulada',
    'VentaAnuladaAntes': '26-venta-anulada-antes',
    'VentaPorEnviar': '26-venta-por-enviar',
    'ListoD': '08d-venta-lista',
    'InicioE': '02e-inicio',
    'ListoE': '08e-venta-lista-imprimir',
    'ListoImprimiendo': '08e-venta-lista-imprimiendo',
    'ListoEnviado': '08e-venta-lista-enviado',
    'ListoNoImprimio': '08e-venta-lista-no-imprimio',
    'ListoApagado': '08e-venta-lista-bluetooth-apagado',
    'VentaImprimir': '26b-venta-imprimir',
    'VentaImprimirAnulada': '26b-venta-imprimir-anulada',
    'VentaImprimirRecien': '26b-venta-imprimir-recien-anulada',
    'VentaImprimirPorEnviar': '26b-venta-imprimir-por-enviar',
    'AjustesD': '18d-ajustes-tiquetera',
    'AjustesElegida': '18d-ajustes-tiquetera-elegida',
    'TiqueteraElegir': '27-tiquetera-elegir',
    'TiqueteraSinModulo': '27-tiquetera-esta-app-no-imprime',
    'TiqueteraSinPermiso': '27-tiquetera-permiso',
    'TiqueteraNegado': '27-tiquetera-permiso-negado',
    'TiqueteraApagado': '27-tiquetera-bluetooth-apagado',
    'TiqueteraNinguna': '27-tiquetera-ninguna',
    'Tiquetera': '27-tiquetera',
    'TiqueteraPrueba': '27-tiquetera-tras-la-prueba',
    'InicioF': '02f-inicio-no-salio-el-papel',
    'FiarB': '07b-fiar',
    'FiarNadie': '07b-fiar-nadie-elegido',
    'FiarSinInternet': '07b-fiar-sin-internet',
    'FiarSinClientes': '07b-fiar-sin-clientes',
    'FiarChico': '07b-fiar-360x640',
    'FiarChicoSinInternet': '07b-fiar-sin-internet-360x640',
    'BuscarCliente': '07c-buscar-cliente',
    'BuscarClienteNada': '07c-buscar-cliente-no-hay',
    'ClienteNuevo': '28-cliente-nuevo',
    'ClienteRepetido': '28-cliente-nuevo-repetido',
    'ClienteSinInternet': '28-cliente-nuevo-sin-internet',
    'ClienteChico': '28-cliente-nuevo-360x640',
    'ClienteCorregir': '28-corregir-cliente',
    'ListoF': '08f-venta-lista-fiada',
    'ListoFChico': '08f-venta-lista-fiada-360x640',
    'FiadosB': '14b-fiados',
    'FiadosSinInternet': '14b-fiados-sin-internet',
    'FiadosVacia': '14b-fiados-vacia',
    'Cuenta': '15b-cuenta',
    'CuentaSinInternet': '15b-cuenta-sin-internet',
    'CuentaAlDia': '15b-cuenta-al-dia',
    'CuentaNoExiste': '15b-cuenta-no-existe',
    'VentaFiada': '26c-venta-fiada',
    'InicioG': '02g-inicio-ultima-fiada',
    'PorEnviarFiado': '24b-por-enviar-fiado',
    'CuentaPago': '15c-cuenta',
    'CuentaAFavor': '15c-cuenta-a-favor',
    'CuentaRedondeo': '15c-cuenta-redondeo-y-anulados',
    'CuentaAnulado': '15c-cuenta-pago-recien-anulado',
    'CuentaEnDuda': '15c-cuenta-pago-sin-confirmar-sin-internet',
    'Pagar': '29-registrar-pago',
    'PagarTodo': '29-registrar-pago-todo-con-redondeo',
    'PagarParte': '29-registrar-pago-una-parte',
    'PagarDeMas': '29-registrar-pago-de-mas',
    'PagarFaltaEnviar': '29-registrar-pago-falta-enviar',
    'PagarSinRespuesta': '29-registrar-pago-sin-respuesta',
    'PagarChico': '29-registrar-pago-360x640',
    'PagarTodoChico': '29-registrar-pago-todo-con-redondeo-360x640',
    'PagarDeMasChico': '29-registrar-pago-de-mas-360x640',
    'PagoAnotado': '29-registrar-pago-anotado',
    'PagoAnotadoTodo': '29-registrar-pago-anotado-todo',
    'Pago': '30-pago',
    'PagoPregunta': '30-pago-pregunta',
    'PagoAnulado': '30-pago-anulado',
    'FiadaH': '26d-venta-fiada',
    'FiadaPregunta': '26d-venta-fiada-pregunta',
    'FiadaAnulada': '26d-venta-fiada-recien-anulada',
    'FiadaAntes': '26d-venta-fiada-anulada-antes',
    'ListoG': '08g-venta-lista-fiada',
    'ListoGChico': '08g-venta-lista-fiada-360x640',
    'FiarC': '07d-fiar-a-favor',
    'BuscarClienteC': '07e-buscar-cliente-a-favor',
    'FiadosC': '14c-fiados-a-favor',
    'ListoH': '08h-venta-lista',
    'ListoSinTiquetera': '08h-venta-lista-sin-tiquetera',
    'ListoNoAbre': '08h-venta-lista-no-se-abrio',
    'ListoHChico': '08h-venta-lista-360x640',
    'ListoHChicoFiada': '08h-venta-lista-fiada-sin-internet-360x640',
    'VentaWhatsapp': '26e-venta',
    'VentaWhatsappSinInternet': '26e-venta-sin-internet',
    'CuentaRecordar': '15d-cuenta',
    'CuentaSinCelular': '15d-cuenta-sin-celular',
    'CuentaFaltaEnviar': '15d-cuenta-falta-enviar',
    'CuentaRecordarSinInternet': '15d-cuenta-sin-internet',
    'CuentaNoAbre': '15d-cuenta-no-se-abrio',
    'RecordarFeriado': '31-recordarle-ahora-feriado',
    'RecordarNocheChico': '31-recordarle-ahora-noche-360x640',
    'AjustesE': '18e-ajustes-celulares',
    'AjustesESinInternet': '18e-ajustes-celulares-sin-internet',
    'Celulares': '32-celulares',
    'CelularesLlena': '32-celulares-llena',
    'CelularesLlenaChico': '32-celulares-llena-360x640',
    'CelularesSoloEste': '32-celulares-solo-este',
    'CelularesUno': '32-celulares-uno-a-la-vez',
    'CelularesPregunta': '32-celulares-pregunta',
    'CelularesCerrado': '32-celulares-recien-cerrado',
    'CelularesSinInternet': '32-celulares-sin-internet',
    'Tope': '33-ya-no-entran-mas',
    'TopeChico': '33-ya-no-entran-mas-360x640',
    'TopeElegido': '33-ya-no-entran-mas-elegido',
    'TopeOtraLista': '33-ya-no-entran-mas-otra-lista',
    'TopeVacia': '33-ya-no-entran-mas-lista-vacia',
    'IngresoCerrado': '20b-ingreso-entraron-con-tu-cuenta',
    'Marcadas': '34-por-revisar',
    'MarcadasChico': '34-por-revisar-360x640',
    'MarcadasVarios': '34-por-revisar-dos-motivos',
    'MarcadasVacia': '34-por-revisar-ninguna',
    'MarcadasSinInternet': '34-por-revisar-sin-internet',
    'InicioH': '02h-inicio-por-revisar',
    'VentasB': '25b-ventas-por-revisar',
    'VentasRevisadas': '25b-ventas-ya-revisadas',
    'IngresoEnviando': '20c-ingreso-enviando',
    'IngresoFaltan': '20c-ingreso-sin-conexion',
    'IngresoFaltanChico': '20c-ingreso-sin-conexion-360x640',
    'IngresoAlEntrar': '20c-ingreso-al-entrar',
    'IngresoListo': '20c-ingreso-listo',
    'IngresoNoEntro': '20c-ingreso-no-entro',
    'BienvenidaFaltan': '01c-bienvenida-sin-conexion',
    'BienvenidaNoEntroChico': '01c-bienvenida-no-entro-360x640',
    'PorEnviarYaEstaba': '24c-por-enviar-ya-estaba',
    'PorEnviarSinSesion': '24c-por-enviar-sin-sesion',
    'CelularesPreguntaB': '32b-celulares-pregunta',
    'ResumenB': '16b-resumen',
    'ResumenAbajo': '16b-resumen-abajo',
    'ResumenSemana': '16b-resumen-7-dias',
    'ResumenSinCosto': '16b-resumen-sin-costo',
    'ResumenPerdida': '16b-resumen-perdida',
    'ResumenVacio': '16b-resumen-sin-ventas',
    'ResumenSinInternet': '16b-resumen-sin-internet',
    'ResumenSinCifras': '16b-resumen-sin-internet-sin-cifras',
    'ResumenSinGanancia': '16b-resumen-sin-ganancia',
    'ResumenChico': '16b-resumen-360x640',
    'InicioI': '02i-inicio',
    'InicioPorEnviar': '02i-inicio-por-enviar',
    'InicioChico': '02i-inicio-360x640',
    'ResumenGastos': '16c-resumen-gastos',
    'ResumenSinGastos': '16c-resumen-sin-gastos',
    'Gastos': '35-gastos',
    'GastosCompras': '35-gastos-compras',
    'GastosVacia': '35-gastos-ninguno',
    'GastosSinInternet': '35-gastos-sin-internet',
    'GastosChico': '35-gastos-360x640',
    'GastoNuevo': '36-anotar-gasto',
    'GastoSinRespuesta': '36-anotar-gasto-sin-respuesta',
    'GastoChico': '36-anotar-gasto-360x640',
    'GastoPregunta': '37-quitar-gasto',
    'AvisosB': '17b-avisos',
    'AvisosAbajo': '17b-avisos-abajo',
    'AvisosNada': '17b-avisos-nada',
    'AvisosSinInternet': '17b-avisos-sin-internet',
    'AvisosChico': '17b-avisos-360x640',
    'InicioJ': '02j-inicio',
    'InicioSinAvisos': '02j-inicio-sin-avisos',
    'InicioNombreLargo': '02j-inicio-nombre-largo-360x640',
    'ProductosF': '09f-productos',
    'ProductosVencen': '09f-productos-por-vencer',
    'ProductosAcabanVacio': '09f-productos-se-acaban-ninguno',
    'ProductoNuevoE': '11e-producto-nuevo',
    'ProductoNuevoChico': '11e-producto-nuevo-aviso-360x640',
    'LlegoD': '12d-llego',
    'LlegoChico': '12d-llego-se-acabo-360x640',
    'ProductoE': '10e-detalle-vence',
    'EtiquetasB': '13b-etiquetas',
    'EtiquetasCero': '13b-etiquetas-en-cero',
    'EtiquetasDetalle': '13b-etiquetas-desde-detalle',
    'EtiquetasVacia': '13b-etiquetas-sin-codigos',
    'EtiquetasSinInternet': '13b-etiquetas-sin-internet',
    'EtiquetasChico': '13b-etiquetas-mas-de-200-360x640',
    'ProductosG': '09g-productos',
    'ProductoF': '10f-detalle-imprimir-etiqueta',
    'ProductoNuevoF': '11f-producto-nuevo-nombre',
    'ProductoNuevoBuscando': '11f-producto-nuevo-buscando-360x640',
    'AjustesF': '18f-ajustes',
    'AjustesFChico': '18f-ajustes-nombres-apagado-360x640',
    'ProductoNuevoG': '11g-producto-nuevo-sin-foto',
    'ProductoNuevoGChico': '11g-producto-nuevo-sin-foto-360x640',
    'ProductoNuevoFoto': '11g-producto-nuevo-con-foto',
    'ProductoNuevoFotoChico': '11g-producto-nuevo-con-foto-360x640',
    'ProductoNuevoFaltaFoto': '11g-producto-nuevo-falta-la-foto-360x640',
    'Foto': '38-foto',
    'FotoChico': '38-foto-360x640',
    'FotoSinPermiso': '38-foto-sin-permiso',
    'FotoPreparando': '38-foto-preparando',
    'ProductoG': '10g-detalle-con-foto',
    'ProductosH': '09h-productos-con-fotos',
    'InicioK': '02k-inicio-con-fotos',
    'EscanearG': '03g-escanear-con-foto',
    'PanelIngreso': '39-panel-ingreso',
    'PanelIngresoAncho': '39-panel-ingreso-1280x800',
    'PanelIngresoErrado': '39-panel-ingreso-datos-errados',
    'PanelIngresoEspera': '39-panel-ingreso-esperar',
    'PanelBodegas': '40-panel-bodegas',
    'PanelBodegasAncho': '40-panel-bodegas-1280x800',
    'PanelBodegasChico': '40-panel-bodegas-nombre-largo-360x640',
    'PanelBodegasNada': '40-panel-bodegas-sin-resultados',
    'PanelBodegasSinConexion': '40-panel-bodegas-sin-conexion',
    'PanelBodega': '41-panel-bodega-sin-pagos',
    'PanelBodegaPagos': '41-panel-bodega',
    'PanelDeshacer': '41-panel-bodega-deshacer',
    'PanelActivar': '42-panel-activar',
    'PanelActivarResumen': '42-panel-activar-resumen',
    'PanelActivarChico': '42-panel-activar-resumen-360x640',
    'PanelActivarDuda': '42-panel-activar-sin-respuesta',
}
# `tam`: el del celular chico, con «-360x640» al final del nombre del archivo.
CHICO=(360,640)
ANCHO=(1280,800)  # el panel en una computadora, con «-1280x800»
def screen(file,title,body,active=None,gap=16,over='',tam=(W,H)):
    S[file]=title
    body,over=[re.sub(r'(\d) (g|kg|ml|L)(?=[<" /])',r'\1&nbsp;\2',x) for x in (body,over)]
    html=f'''<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>{title}</title>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap">
<style>
body{{margin:0}}
a{{color:#0b6e50}}a:hover{{color:#095a41}}
input::placeholder{{color:#5b7068}}
</style>
</head>
<body>
<div style="position: relative; width: {tam[0]}px; height: {tam[1]}px; box-sizing: border-box; overflow: hidden; font-family: Poppins, system-ui, sans-serif; color: {INK}; background: {BG}">
<main style="box-sizing: border-box; padding: 26px 20px 0; display: flex; flex-direction: column; gap: {gap}px">
{body}
</main>
{nav(active) if active else ''}{over}
</div>
</body>
</html>
'''
    html=re.sub(r'href="(\w+)\.dc\.html"',lambda m:f'href="{NOMBRES.get(m[1],m[1])}.html"',html)
    open(f'{ROOT}/../fuente/{NOMBRES[file]}.html','w').write(html)
def bars(code,h=70,m=2):
    L="0001101 0011001 0010011 0111101 0100011 0110001 0101111 0111011 0110111 0001011".split()
    R=[''.join('10'[int(c)] for c in l) for l in L]; G=[r[::-1] for r in R]; PT="LLLLLL LLGLGG LLGGLG LLGGGL LGLLGG LGGLLG LGGGLL LGLGLG LGLGGL LGGLGL".split()
    b='101'+''.join((L if p=='L' else G)[int(d)] for d,p in zip(code[1:7],PT[int(code[0])]))+'01010'+''.join(R[int(d)] for d in code[7:])+'101'
    d=''.join(f'M{x.start()} 0h{len(x.group())}v40h-{len(x.group())}z' for x in re.finditer('1+',b))
    return f'<svg viewBox="0 0 95 40" width="{95*m}" height="{h}" preserveAspectRatio="none" role="img" aria-label="Código de barras {code}" shape-rendering="crispEdges"><path d="{d}" fill="{INK}"></path></svg>'
