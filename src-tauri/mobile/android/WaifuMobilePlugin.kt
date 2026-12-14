package com.waifuprompter.app

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.provider.OpenableColumns
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.ByteArrayOutputStream
import java.nio.charset.CodingErrorAction
import java.nio.ByteBuffer

@InvokeArg
class ExportArgs { lateinit var name: String; lateinit var content: String }
@InvokeArg
class CopyArgs { lateinit var text: String }

@TauriPlugin
class WaifuMobilePlugin(private val activity: Activity): Plugin(activity) {
    private val limit = 10_000_000
    private fun cancelled(invoke: Invoke) = invoke.resolve(JSObject().apply { put("cancelled", true) })
    private fun fail(invoke: Invoke, error: Exception) = invoke.reject(error.message ?: "Document operation failed")
    override fun load(webView: WebView) {
        val owner = activity as? ComponentActivity ?: return
        owner.runOnUiThread {
            owner.onBackPressedDispatcher.addCallback(owner, object: OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    webView.evaluateJavascript("Boolean(window.waifuHandleBack && window.waifuHandleBack())") { handled ->
                        if (handled != "true") owner.moveTaskToBack(true)
                    }
                }
            })
        }
    }
    @Command
    fun importJson(invoke: Invoke) {
        try {
            val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "*/*"
            }
            startActivityForResult(invoke, intent, "importResult")
        } catch (e: Exception) { fail(invoke, e) }
    }
    @ActivityCallback
    fun importResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode == Activity.RESULT_CANCELED) { cancelled(invoke); return }
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) { invoke.reject("No document selected"); return }
        Thread {
            try {
                val resolver = activity.contentResolver
                val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                    if (it.moveToFirst()) it.getString(0) else null
                } ?: "styling.json"
                val bytes = resolver.openInputStream(uri)?.use { input ->
                    val output = ByteArrayOutputStream(); val buffer = ByteArray(8192)
                    while (true) {
                        val n = input.read(buffer); if (n < 0) break
                        if (output.size() + n > limit) error("Dataset exceeds 10 MB")
                        output.write(buffer, 0, n)
                    }; output.toByteArray()
                } ?: error("Cannot open document")
                val text = Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString()
                invoke.resolve(JSObject().apply { put("name", name); put("content", text) })
            } catch (e: Exception) { fail(invoke, e) }
        }.start()
    }
    @Command
    fun exportJson(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(ExportArgs::class.java)
            require(args.content.toByteArray(Charsets.UTF_8).size <= limit) { "Document exceeds 10 MB" }
            val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE); type = "application/json"
                putExtra(Intent.EXTRA_TITLE, args.name)
            }
            startActivityForResult(invoke, intent, "exportResult")
        } catch (e: Exception) { fail(invoke, e) }
    }
    @ActivityCallback
    fun exportResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode == Activity.RESULT_CANCELED) { cancelled(invoke); return }
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) { invoke.reject("No export destination"); return }
        Thread {
            try {
                val args = invoke.parseArgs(ExportArgs::class.java)
                activity.contentResolver.openOutputStream(uri, "wt")?.use { it.write(args.content.toByteArray(Charsets.UTF_8)) } ?: error("Cannot write document")
                invoke.resolve(JSObject().apply { put("name", args.name) })
            } catch (e: Exception) { fail(invoke, e) }
        }.start()
    }
    @Command
    fun copyText(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(CopyArgs::class.java)
            val clipboard = activity.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
            clipboard.setPrimaryClip(ClipData.newPlainText("Waifu Prompter", args.text))
            invoke.resolve(JSObject())
        } catch (e: Exception) { fail(invoke, e) }
    }
}
