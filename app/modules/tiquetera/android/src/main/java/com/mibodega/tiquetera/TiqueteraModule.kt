package com.mibodega.tiquetera

import android.Manifest.permission.BLUETOOTH_CONNECT
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.os.Build
import expo.modules.kotlin.functions.Coroutine
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.io.IOException
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

// El puente entre la app y el Bluetooth del celular. Solo dice si hay Bluetooth, lista lo que ya está
// unido y manda bytes. No sabe de ventas ni de papeles, no busca aparatos y no escribe en el registro.
// Lo que recibe y contesta cada función está en `app/src/tiquetera/nativo.ts`.

// El canal con que las tiqueteras reciben texto. Es el mismo en todas las marcas.
private val CANAL_SERIE = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")

// El papel se manda en trozos de este tamaño, y cada trozo tiene su propio plazo.
private const val TROZO = 512

// Cada aparato dice qué es con un número. De ese número se mira solo TIPO, y una impresora da IMPRESORA.
private const val TIPO = 0x1F80
private const val IMPRESORA = 0x0680

class TiqueteraModule : Module() {
  // Las tres funciones que ve la app. Con «Coroutine», la pantalla sigue andando mientras espera.
  override fun definition() = ModuleDefinition {
    Name("Tiquetera")

    Function("bluetooth") {
      when (adaptador()?.isEnabled) {
        null -> "no_hay"
        true -> "prendido"
        false -> "apagado"
      }
    }

    AsyncFunction("unidas") Coroutine { ->
      try {
        unidas()?.map {
          val impresora = it.bluetoothClass?.deviceClass?.and(TIPO) == IMPRESORA
          mapOf("direccion" to it.address, "nombre" to it.name.orEmpty(), "impresora" to impresora)
        }
      } catch (e: SecurityException) {
        null
      }
    }

    // NonCancellable: si la app se recarga a la mitad, el envío igual termina y suelta la tiquetera.
    AsyncFunction("enviar") Coroutine { direccion: String, bytes: ByteArray, plazoMs: Long, reposoMs: Long ->
      withContext(Dispatchers.IO + NonCancellable) { enviar(direccion, bytes, plazoMs, reposoMs) }
    }
  }

  // El Bluetooth del celular. Es null si no tiene.
  private fun adaptador() = appContext.reactContext?.getSystemService(BluetoothManager::class.java)?.adapter

  // Lo que ya está unido al Bluetooth, o null si falta el permiso. El permiso se mira primero porque,
  // con el Bluetooth apagado, Android contesta una lista vacía aunque falte.
  private fun unidas(): Set<BluetoothDevice>? {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
      appContext.reactContext?.checkSelfPermission(BLUETOOTH_CONNECT) != PERMISSION_GRANTED
    ) {
      return null
    }
    return adaptador()?.bondedDevices.orEmpty()
  }

  // Conecta, manda todo y cierra. Contesta «enviado» o el nombre de la falla.
  private suspend fun enviar(direccion: String, bytes: ByteArray, plazoMs: Long, reposoMs: Long): String {
    var conexion: BluetoothSocket? = null
    var conectado = false
    return try {
      val unidas = unidas() ?: return "sin_permiso"
      if (adaptador()?.isEnabled != true) return "apagado"
      val aparato = unidas.find { it.address == direccion } ?: return "olvidada"

      val abierta = aparato.createRfcommSocketToServiceRecord(CANAL_SERIE)
      conexion = abierta
      conPlazo(abierta, plazoMs) { abierta.connect() }
      conectado = true
      for (desde in bytes.indices step TROZO) {
        conPlazo(abierta, plazoMs) { abierta.outputStream.write(bytes, desde, minOf(TROZO, bytes.size - desde)) }
      }
      // La tiquetera imprime más lento de lo que recibe. Cerrar enseguida le cortaría el final.
      delay(reposoMs)
      // Si un plazo se venció justo al terminar su paso, la conexión ya está cerrada y falta un pedazo.
      if (abierta.isConnected) "enviado" else "se_corto"
    } catch (e: SecurityException) {
      "sin_permiso"
    } catch (e: IOException) {
      if (conectado) "se_corto" else "no_conecta"
    } finally {
      // Pase lo que pase, se suelta: otro celular puede usarla.
      conexion?.let(::cerrar)
    }
  }

  // Android no deja ponerle plazo a conectar ni a escribir. Por eso corre un reloj aparte: si se vence,
  // cierra la conexión, y el paso que estaba esperando falla con IOException.
  private suspend fun conPlazo(conexion: BluetoothSocket, plazoMs: Long, paso: () -> Unit) = coroutineScope {
    val reloj = launch {
      delay(plazoMs)
      cerrar(conexion)
    }
    try {
      paso()
    } finally {
      reloj.cancel()
    }
  }

  // Cerrar algo que ya se cortó puede fallar, y no importa.
  private fun cerrar(conexion: BluetoothSocket) {
    runCatching { conexion.close() }
  }
}
