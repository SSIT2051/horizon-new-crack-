package dev.horizon.android.net

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.URL

/** The server's `/api/v1` control API, with the bearer token from `.horizon/api.json`. */
class ServerClient(private val baseUrl: String, private val token: String) {
    suspend fun status(): JSONObject = request("GET", "status")

    suspend fun players(): JSONObject = request("GET", "players")

    suspend fun start(): JSONObject = request("POST", "start")

    suspend fun stop(): JSONObject = request("POST", "stop")

    suspend fun restart(): JSONObject = request("POST", "restart")

    suspend fun command(line: String): JSONObject =
        request("POST", "command", JSONObject().put("line", line))

    private suspend fun request(
        method: String,
        path: String,
        body: JSONObject? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        val root = baseUrl.trim().trimEnd('/')
        require(root.startsWith("http://") || root.startsWith("https://")) {
            "The address must start with http:// or https://."
        }
        val connection = (URL("$root/api/v1/$path").openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = 8_000
            readTimeout = 8_000
            setRequestProperty("Accept", "application/json")
            if (token.isNotBlank()) {
                setRequestProperty("Authorization", "Bearer ${token.trim()}")
            }
            if (body != null) {
                doOutput = true
                setRequestProperty("Content-Type", "application/json")
            }
        }
        try {
            if (body != null) {
                connection.outputStream.use { it.write(body.toString().toByteArray()) }
            }
            val code = connection.responseCode
            val stream = if (code in 200..299) connection.inputStream else connection.errorStream
            val text = stream?.let {
                BufferedReader(InputStreamReader(it)).use(BufferedReader::readText)
            }.orEmpty()
            if (code !in 200..299) {
                val detail = runCatching { JSONObject(text).optString("error") }.getOrNull()
                throw IllegalStateException(
                    if (!detail.isNullOrBlank()) detail else "The server answered HTTP $code.",
                )
            }
            if (text.isBlank()) JSONObject() else JSONObject(text)
        } finally {
            connection.disconnect()
        }
    }
}
