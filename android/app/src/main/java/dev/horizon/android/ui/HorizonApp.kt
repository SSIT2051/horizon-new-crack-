package dev.horizon.android.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.horizon.android.net.ServerClient
import kotlinx.coroutines.launch
import org.json.JSONObject

private enum class HorizonPage(val label: String) {
    Home("Home"),
    Instances("Instances"),
    Mods("Mods"),
    Servers("Servers"),
    Wardrobe("Wardrobe"),
    Shop("Shop"),
    Settings("Settings"),
}

@Composable
fun HorizonApp() {
    var page by rememberSaveable { mutableStateOf(HorizonPage.Home) }
    var desktopNotice by remember { mutableStateOf<String?>(null) }

    Box(Modifier.fillMaxSize().background(Page)) {
        SunsetBackground()
        Column(Modifier.fillMaxSize().systemBarsPadding()) {
            TopBar(onSettings = { page = HorizonPage.Settings })
            PageTabs(selected = page, onSelect = { page = it })
            Box(Modifier.fillMaxWidth().weight(1f)) {
                when (page) {
                    HorizonPage.Home -> HomePage(
                        onDesktopOnly = { desktopNotice = it },
                        onServers = { page = HorizonPage.Servers },
                        onShop = { page = HorizonPage.Shop },
                    )
                    HorizonPage.Instances -> InstancesPage(onDesktopOnly = { desktopNotice = it })
                    HorizonPage.Mods -> ModsPage()
                    HorizonPage.Servers -> ServersPage()
                    HorizonPage.Wardrobe -> WardrobePage(onShop = { page = HorizonPage.Shop })
                    HorizonPage.Shop -> ShopPage(onDesktopOnly = { desktopNotice = it })
                    HorizonPage.Settings -> SettingsPage()
                }
            }
        }
    }

    desktopNotice?.let { message ->
        AlertDialog(
            onDismissRequest = { desktopNotice = null },
            title = { Text("Desktop feature", style = MaterialThemeType.titleLarge) },
            text = { Text(message, style = MaterialThemeType.bodyLarge) },
            confirmButton = {
                TextButton(onClick = { desktopNotice = null }) {
                    Text("Got it", color = Accent, style = MaterialThemeType.titleMedium)
                }
            },
            containerColor = Color(0xFF171222),
            titleContentColor = InkFull,
            textContentColor = InkBody,
        )
    }
}

private val MaterialThemeType
    @Composable
    @ReadOnlyComposable
    get() = androidx.compose.material3.MaterialTheme.typography

@Composable
private fun SunsetBackground() {
    Canvas(Modifier.fillMaxSize()) {
        drawRect(Brush.verticalGradient(listOf(Color(0xFF1B1233), Page, Color(0xFF07050F))))
        drawCircle(
            brush = Brush.radialGradient(
                listOf(Accent.copy(alpha = 0.28f), Color.Transparent),
                center = Offset(size.width * 0.85f, size.height * 0.08f),
                radius = size.width * 0.75f,
            ),
            radius = size.width * 0.75f,
            center = Offset(size.width * 0.85f, size.height * 0.08f),
        )
        drawCircle(
            brush = Brush.radialGradient(
                listOf(Color(0xFF3D1D6B).copy(alpha = 0.35f), Color.Transparent),
                center = Offset(size.width * 0.05f, size.height * 0.55f),
                radius = size.width * 0.7f,
            ),
            radius = size.width * 0.7f,
            center = Offset(size.width * 0.05f, size.height * 0.55f),
        )
    }
}

@Composable
private fun TopBar(onSettings: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(38.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(Brush.linearGradient(listOf(Accent, Color(0xFF9B7BFF)))),
            contentAlignment = Alignment.Center,
        ) { Text("H", style = MaterialThemeType.titleLarge, color = Color.White) }
        Spacer(Modifier.width(11.dp))
        Column {
            Text("Horizon", style = MaterialThemeType.titleLarge)
            Text("ANDROID PREVIEW", style = MaterialThemeType.labelSmall)
        }
        Spacer(Modifier.weight(1f))
        Box(
            Modifier
                .size(40.dp)
                .clip(CircleShape)
                .background(Fill)
                .clickable(onClick = onSettings),
            contentAlignment = Alignment.Center,
        ) { Text("⚙", fontSize = 20.sp, color = InkStrong) }
    }
}

@Composable
private fun PageTabs(selected: HorizonPage, onSelect: (HorizonPage) -> Unit) {
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 20.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        HorizonPage.entries.forEach { page ->
            val active = page == selected
            Box(
                Modifier
                    .clip(PillShape)
                    .background(if (active) Accent.copy(alpha = 0.20f) else Color.Transparent)
                    .then(
                        if (active) Modifier.border(1.dp, Accent.copy(alpha = 0.45f), PillShape)
                        else Modifier,
                    )
                    .clickable { onSelect(page) }
                    .padding(horizontal = 13.dp, vertical = 9.dp),
            ) {
                Text(page.label, style = MaterialThemeType.labelLarge, color = if (active) InkFull else InkMuted)
            }
        }
    }
    Spacer(Modifier.height(6.dp))
}

@Composable
private fun HomePage(
    onDesktopOnly: (String) -> Unit,
    onServers: () -> Unit,
    onShop: () -> Unit,
) {
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                EditionChip("HORIZON", selected = true)
                EditionChip("JAVA", selected = false)
            }
        }
        item {
            Text("Survival", style = MaterialThemeType.displayLarge)
            Text(
                "Played for 2 h 14 min",
                style = MaterialThemeType.bodyMedium,
                color = InkMuted,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
        item {
            Row(
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PlayButton(
                    modifier = Modifier.weight(1f),
                    onClick = {
                        onDesktopOnly(
                            "Horizon Android is the touch companion. Starting the Java game still happens on the desktop launcher; this build cannot launch Java on Android.",
                        )
                    },
                )
                VersionPill("26.3")
                IconTile("▦", "Mods") {
                    onDesktopOnly("Mod management is on the desktop launcher in this preview.")
                }
                IconTile("▣", "Folder") {
                    onDesktopOnly("Instance folders are on the desktop launcher in this preview.")
                }
            }
        }
        item { JoinFriendCard() }
        item {
            SectionHeader("Continue", "All instances")
            Spacer(Modifier.height(10.dp))
            InstanceCard(
                name = "Survival",
                detail = "Horizon 26.3 · 2 h ago",
                accent = Accent,
                onClick = {
                    onDesktopOnly("Instances open in the desktop launcher; this preview shows the mobile layout.")
                },
            )
        }
        item {
            GlassCard {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    StatusDot(Live)
                    Spacer(Modifier.width(10.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Server control", style = MaterialThemeType.titleMedium)
                        Text(
                            "Connect to a running Horizon server from your phone.",
                            style = MaterialThemeType.bodyMedium,
                            color = InkMuted,
                        )
                    }
                    SmallButton("Open", onServers)
                }
            }
        }
        item {
            GlassCard {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        Modifier
                            .size(52.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(Brush.linearGradient(listOf(Accent.copy(alpha = 0.65f), Color(0xFFB38BFF)))),
                        contentAlignment = Alignment.Center,
                    ) { Text("✦", fontSize = 24.sp, color = Color.White) }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Founder's set", style = MaterialThemeType.titleMedium)
                        Text("Wardrobe and shop preview", style = MaterialThemeType.bodyMedium, color = InkMuted)
                    }
                    SmallButton("Shop", onShop)
                }
            }
        }
    }
}

@Composable
private fun InstancesPage(onDesktopOnly: (String) -> Unit) {
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            SectionHeader("Instances", "New") {
                onDesktopOnly("Creating an instance is part of the desktop launcher in this preview.")
            }
        }
        items(
            listOf(
                Triple("Survival", "Horizon 26.3 · last played 2 h ago", Accent),
                Triple("Creative", "Horizon 26.3 · last played yesterday", Color(0xFF2DBE8A)),
                Triple("Java 1.21", "Java Edition · last played 3 days ago", Color(0xFFE0A34A)),
            ),
        ) { (name, detail, accent) ->
            InstanceCard(
                name = name,
                detail = detail,
                accent = accent,
                onClick = {
                    onDesktopOnly("This preview mirrors the instance list; the desktop launcher starts the game.")
                },
            )
        }
        item {
            GlassCard {
                Text("Same data folder", style = MaterialThemeType.titleMedium)
                Text(
                    "Horizon on desktop and this Android preview share the same design language, but worlds and instances stay on the PC.",
                    style = MaterialThemeType.bodyMedium,
                    color = InkMuted,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
        }
    }
}

@Composable
private fun ModsPage() {
    val enabled = remember {
        mutableStateMapOf(
            "Sodium" to true,
            "Iris Shaders" to true,
            "Lithium" to true,
            "Horizon API" to true,
            "Continuity" to false,
        )
    }
    var query by rememberSaveable { mutableStateOf("") }
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item { SectionHeader("Mods", "Browse") }
        item {
            HorizonField(value = query, onValueChange = { query = it }, placeholder = "Search mods")
        }
        items(enabled.keys.filter { it.contains(query, ignoreCase = true) }.toList()) { mod ->
            GlassCard {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        Modifier.size(42.dp).clip(RoundedCornerShape(12.dp)).background(Fill),
                        contentAlignment = Alignment.Center,
                    ) { Text(mod.take(1), style = MaterialThemeType.titleLarge, color = AccentSoft) }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(mod, style = MaterialThemeType.titleMedium)
                        Text(
                            if (enabled[mod] == true) "Enabled" else "Disabled",
                            style = MaterialThemeType.bodyMedium,
                            color = if (enabled[mod] == true) Live else InkMuted,
                        )
                    }
                    Switch(
                        checked = enabled[mod] == true,
                        onCheckedChange = { enabled[mod] = it },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = Color.White,
                            checkedTrackColor = Accent,
                            uncheckedThumbColor = InkMuted,
                            uncheckedTrackColor = FillStrong,
                            uncheckedBorderColor = Color.Transparent,
                        ),
                    )
                }
            }
        }
        item {
            Text(
                "Mod files are prepared by the desktop launcher. This preview keeps the same controls and look.",
                style = MaterialThemeType.bodyMedium,
                color = InkFaint,
            )
        }
    }
}

@Composable
private fun ServersPage() {
    var address by rememberSaveable { mutableStateOf("http://127.0.0.1:8130") }
    var token by remember { mutableStateOf("") }
    var status by remember { mutableStateOf<JSONObject?>(null) }
    var players by remember { mutableStateOf<JSONObject?>(null) }
    var message by remember { mutableStateOf("Enter the LAN address and token from .horizon/api.json.") }
    var busy by remember { mutableStateOf(false) }
    var command by remember { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current

    fun refresh() {
        if (busy) return
        scope.launch {
            busy = true
            message = "Refreshing…"
            try {
                val client = ServerClient(address, token)
                status = client.status()
                players = client.players()
                message = ""
            } catch (e: Exception) {
                message = e.message ?: "Cannot reach the server."
            } finally {
                busy = false
            }
        }
    }

    fun action(label: String, block: suspend ServerClient.() -> JSONObject) {
        if (busy) return
        scope.launch {
            busy = true
            message = "$label…"
            try {
                ServerClient(address, token).block()
                message = "Done."
                val client = ServerClient(address, token)
                status = client.status()
                players = client.players()
            } catch (e: Exception) {
                message = e.message ?: "The action failed."
            } finally {
                busy = false
            }
        }
    }

    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { SectionHeader("Servers", if (busy) "Working…" else "Connect") { refresh() } }
        item {
            GlassCard {
                Text("Control API", style = MaterialThemeType.titleMedium)
                Text(
                    "The server writes its address and token to .horizon/api.json. Expose the API on your LAN, not the public internet.",
                    style = MaterialThemeType.bodyMedium,
                    color = InkMuted,
                    modifier = Modifier.padding(top = 4.dp, bottom = 12.dp),
                )
                HorizonField(address, { address = it }, "http://192.168.1.10:8130")
                Spacer(Modifier.height(10.dp))
                HorizonField(token, { token = it }, "Bearer token", password = true)
                Spacer(Modifier.height(12.dp))
                PrimaryButton(
                    text = if (busy) "Connecting…" else "Connect",
                    onClick = { refresh() },
                    enabled = !busy,
                )
                if (message.isNotBlank()) {
                    Text(
                        message,
                        style = MaterialThemeType.bodyMedium,
                        color = if (message == "Done.") Live else InkMuted,
                        modifier = Modifier.padding(top = 10.dp),
                    )
                }
            }
        }
        status?.let { s ->
            item {
                GlassCard {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        StatusDot(Live)
                        Spacer(Modifier.width(9.dp))
                        Text("Live status", style = MaterialThemeType.titleMedium)
                    }
                    Spacer(Modifier.height(10.dp))
                    StatusLine("Phase", s.optString("phase", "—"))
                    StatusLine("Version", s.optString("version", "—"))
                    StatusLine("Uptime", "${s.optLong("uptime_seconds")} s")
                    StatusLine("Crashes", s.optInt("crashes").toString())
                    s.optJSONObject("sample")?.let { sample ->
                        Spacer(Modifier.height(8.dp))
                        Text(sample.toString(2), style = MaterialThemeType.bodyMedium, color = InkMuted)
                    }
                }
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ActionButton("Start", Modifier.weight(1f), enabled = !busy) {
                    action("Starting") { start() }
                }
                ActionButton("Restart", Modifier.weight(1f), enabled = !busy) {
                    action("Restarting") { restart() }
                }
                ActionButton("Stop", Modifier.weight(1f), enabled = !busy, danger = true) {
                    action("Stopping") { stop() }
                }
            }
        }
        players?.let { p ->
            item {
                GlassCard {
                    val online = p.optJSONArray("online")
                    Text(
                        "Players · ${online?.length() ?: 0} / ${p.optInt("max_players")}",
                        style = MaterialThemeType.titleMedium,
                    )
                    Spacer(Modifier.height(8.dp))
                    if (online == null || online.length() == 0) {
                        Text("No one is online.", style = MaterialThemeType.bodyMedium, color = InkMuted)
                    } else {
                        for (i in 0 until online.length()) {
                            val player = online.optJSONObject(i) ?: continue
                            Row(
                                Modifier.fillMaxWidth().padding(vertical = 5.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Box(
                                    Modifier.size(26.dp).clip(RoundedCornerShape(8.dp)).background(Fill),
                                    contentAlignment = Alignment.Center,
                                ) { Text(player.optString("name").take(1), color = AccentSoft) }
                                Spacer(Modifier.width(9.dp))
                                Text(
                                    player.optString("name"),
                                    style = MaterialThemeType.bodyLarge,
                                    color = InkStrong,
                                    modifier = Modifier.weight(1f),
                                )
                                Text(
                                    "${player.optLong("ping_ms")} ms",
                                    style = MaterialThemeType.bodyMedium,
                                    color = InkMuted,
                                )
                            }
                        }
                    }
                }
            }
        }
        item {
            GlassCard {
                Text("Console", style = MaterialThemeType.titleMedium)
                Spacer(Modifier.height(8.dp))
                HorizonField(
                    command,
                    { command = it },
                    "say hello",
                    imeAction = ImeAction.Send,
                    onSend = {
                        if (command.isNotBlank() && !busy) {
                            val line = command
                            command = ""
                            focus.clearFocus()
                            scope.launch {
                                busy = true
                                message = "Sending…"
                                try {
                                    val answer = ServerClient(address, token).command(line)
                                    message = answer.toString()
                                } catch (e: Exception) {
                                    message = e.message ?: "The command failed."
                                } finally {
                                    busy = false
                                }
                            }
                        }
                    },
                )
            }
        }
    }
}

@Composable
private fun WardrobePage(onShop: () -> Unit) {
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { SectionHeader("Wardrobe", "Shop") { onShop() } }
        item {
            GlassCard {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(230.dp)
                        .clip(RoundedCornerShape(16.dp))
                        .background(Brush.verticalGradient(listOf(Accent.copy(alpha = 0.35f), Color(0xFF1A1030)))),
                    contentAlignment = Alignment.Center,
                ) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Box(
                            Modifier.size(74.dp).clip(RoundedCornerShape(18.dp)).background(Color(0xFF2DBE8A)),
                            contentAlignment = Alignment.Center,
                        ) { Text("S", style = MaterialThemeType.displayLarge, color = Color.White) }
                        Spacer(Modifier.height(12.dp))
                        Text("Steve", style = MaterialThemeType.titleLarge)
                        Text("Ely.by account · preview", style = MaterialThemeType.bodyMedium, color = InkMuted)
                    }
                }
                Spacer(Modifier.height(12.dp))
                Text(
                    "Cosmetics are drawn by Horizon clients. The full wardrobe is on the desktop launcher; this preview keeps the cards and touch layout.",
                    style = MaterialThemeType.bodyMedium,
                    color = InkMuted,
                )
            }
        }
        item { Text("Owned", style = MaterialThemeType.titleMedium, modifier = Modifier.padding(top = 4.dp)) }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                CosmeticCard("Hat", "🎩", Modifier.weight(1f))
                CosmeticCard("Wings", "🪽", Modifier.weight(1f))
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                CosmeticCard("Trail", "✦", Modifier.weight(1f))
                CosmeticCard("Pet", "🐾", Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun ShopPage(onDesktopOnly: (String) -> Unit) {
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { SectionHeader("Shop", "Wardrobe") }
        item {
            GlassCard {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(180.dp)
                        .clip(RoundedCornerShape(16.dp))
                        .background(Brush.linearGradient(listOf(Accent, Color(0xFFB18CFF), Color(0xFF3D1D6B))))
                        .padding(18.dp),
                ) {
                    Column(Modifier.align(Alignment.BottomStart)) {
                        Text("FOUNDER'S SET", style = MaterialThemeType.labelSmall, color = Color.White.copy(alpha = 0.8f))
                        Text("Own the first drop", style = MaterialThemeType.headlineMedium, color = Color.White)
                        Text("Hat · Wings · Trail · Name tag", style = MaterialThemeType.bodyMedium, color = Color.White.copy(alpha = 0.8f))
                    }
                }
                Spacer(Modifier.height(12.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text("\$4.99", style = MaterialThemeType.titleLarge)
                    Spacer(Modifier.weight(1f))
                    SmallButton("Get") {
                        onDesktopOnly("Paddle checkout opens from the desktop launcher or the Horizon website.")
                    }
                }
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ShopItem("Companion", "🐾", "\$2.99", Modifier.weight(1f)) {
                    onDesktopOnly("Checkout opens on the Horizon website.")
                }
                ShopItem("Aura", "✦", "\$1.99", Modifier.weight(1f)) {
                    onDesktopOnly("Checkout opens on the Horizon website.")
                }
            }
        }
        item {
            Text(
                "Purchases and cosmetics sync through the desktop launcher. This Android preview does not process payments.",
                style = MaterialThemeType.bodyMedium,
                color = InkFaint,
            )
        }
    }
}

@Composable
private fun SettingsPage() {
    var autoUpdate by rememberSaveable { mutableStateOf(true) }
    var reduceMotion by rememberSaveable { mutableStateOf(false) }
    LazyColumn(
        contentPadding = PaddingValues(20.dp, 10.dp, 20.dp, 34.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { SectionHeader("Settings", "v0.1.0") }
        item {
            GlassCard {
                Text("Account", style = MaterialThemeType.titleMedium)
                Spacer(Modifier.height(8.dp))
                SettingRow("Ely.by", "Sign in on the desktop launcher", accent = true)
                SettingRow("Microsoft", "Not used by this fork", accent = false)
            }
        }
        item {
            GlassCard {
                Text("Game", style = MaterialThemeType.titleMedium)
                Spacer(Modifier.height(8.dp))
                SettingToggle("Auto-update mods", "Registry mods update at start", autoUpdate) { autoUpdate = it }
                SettingToggle("Reduce motion", "Fewer background transitions", reduceMotion) { reduceMotion = it }
                SettingRow("Data collection", "Removed in this fork", accent = false)
            }
        }
        item {
            GlassCard {
                Text("Android preview", style = MaterialThemeType.titleMedium)
                Text(
                    "This is the stripped-down native shell for phones. It mirrors Horizon's glass look, navigation and server controls. Java game launch, mod installs and world management stay on the desktop app.",
                    style = MaterialThemeType.bodyMedium,
                    color = InkMuted,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
        }
        item {
            GlassCard {
                SettingRow("Desktop launcher", "Horizon Offline Launcher", accent = false)
                SettingRow("Updates", "Handled by the desktop launcher", accent = false)
                SettingRow("Version", "0.1.0 · arm64 preview", accent = false)
            }
        }
    }
}

@Composable
private fun EditionChip(label: String, selected: Boolean) {
    Box(
        Modifier
            .clip(PillShape)
            .background(if (selected) Accent.copy(alpha = 0.20f) else Fill)
            .border(1.dp, if (selected) Accent.copy(alpha = 0.5f) else Stroke, PillShape)
            .padding(horizontal = 12.dp, vertical = 7.dp),
    ) {
        Text(label, style = MaterialThemeType.labelSmall, color = if (selected) InkFull else InkMuted)
    }
}

@Composable
private fun PlayButton(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Box(
        modifier
            .height(56.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(Brush.linearGradient(listOf(Accent, Color(0xFF9B7BFF))))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Play", style = MaterialThemeType.titleMedium, color = Color.White)
            Spacer(Modifier.width(8.dp))
            Text("▶", fontSize = 14.sp, color = Color.White.copy(alpha = 0.85f))
        }
    }
}

@Composable
private fun VersionPill(version: String) {
    Column(
        Modifier
            .height(56.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(Fill)
            .border(1.dp, Stroke, RoundedCornerShape(14.dp))
            .padding(horizontal = 12.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text("VERSION", style = MaterialThemeType.labelSmall.copy(letterSpacing = 0.8.sp))
        Text(version, style = MaterialThemeType.titleMedium)
    }
}

@Composable
private fun IconTile(glyph: String, label: String, onClick: () -> Unit) {
    Column(
        Modifier
            .width(56.dp)
            .height(56.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(Fill)
            .border(1.dp, Stroke, RoundedCornerShape(14.dp))
            .clickable(onClick = onClick),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(glyph, fontSize = 18.sp, color = InkStrong)
        Text(label, style = MaterialThemeType.labelSmall.copy(letterSpacing = 0.2.sp), color = InkMuted)
    }
}

@Composable
private fun JoinFriendCard() {
    var code by rememberSaveable { mutableStateOf("") }
    GlassCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text("Join a friend", style = MaterialThemeType.titleMedium)
                Text("Enter an invite code", style = MaterialThemeType.bodyMedium, color = InkMuted)
            }
            Box(
                Modifier
                    .width(170.dp)
                    .height(42.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(Fill)
                    .border(1.dp, Stroke, RoundedCornerShape(10.dp))
                    .padding(horizontal = 10.dp),
                contentAlignment = Alignment.CenterStart,
            ) {
                androidx.compose.foundation.text.BasicTextField(
                    value = code,
                    onValueChange = { code = it.uppercase().take(8) },
                    singleLine = true,
                    textStyle = MaterialThemeType.bodyLarge.copy(color = InkFull),
                    cursorBrush = Brush.verticalGradient(listOf(Accent, Accent)),
                    modifier = Modifier.fillMaxWidth(),
                    decorationBox = { inner ->
                        if (code.isEmpty()) {
                            Text("ABCD-1234", style = MaterialThemeType.bodyMedium, color = InkFaint)
                        }
                        inner()
                    },
                )
            }
        }
    }
}

@Composable
private fun InstanceCard(name: String, detail: String, accent: Color, onClick: () -> Unit) {
    GlassCard(Modifier.clickable(onClick = onClick)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier
                    .size(52.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(Brush.linearGradient(listOf(accent, accent.copy(alpha = 0.55f)))),
                contentAlignment = Alignment.Center,
            ) { Text(name.take(1), style = MaterialThemeType.titleLarge, color = Color.White) }
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Text(name, style = MaterialThemeType.titleMedium)
                Text(detail, style = MaterialThemeType.bodyMedium, color = InkMuted)
            }
            Box(
                Modifier.size(38.dp).clip(CircleShape).background(FillStrong),
                contentAlignment = Alignment.Center,
            ) { Text("▶", fontSize = 13.sp, color = InkStrong) }
        }
    }
}

@Composable
private fun CosmeticCard(label: String, glyph: String, modifier: Modifier = Modifier) {
    GlassCard(modifier.height(130.dp)) {
        Box(
            Modifier
                .fillMaxWidth()
                .height(64.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(Fill),
            contentAlignment = Alignment.Center,
        ) { Text(glyph, fontSize = 30.sp) }
        Spacer(Modifier.height(8.dp))
        Text(label, style = MaterialThemeType.titleMedium)
        Text("Owned", style = MaterialThemeType.bodyMedium, color = Live)
    }
}

@Composable
private fun ShopItem(
    label: String,
    glyph: String,
    price: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    GlassCard(modifier.clickable(onClick = onClick)) {
        Box(
            Modifier
                .fillMaxWidth()
                .height(72.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(Brush.linearGradient(listOf(Accent.copy(alpha = 0.25f), Fill))),
            contentAlignment = Alignment.Center,
        ) { Text(glyph, fontSize = 28.sp) }
        Spacer(Modifier.height(8.dp))
        Text(label, style = MaterialThemeType.titleMedium)
        Text(price, style = MaterialThemeType.bodyMedium, color = AccentSoft)
    }
}

@Composable
private fun SettingRow(label: String, detail: String, accent: Boolean) {
    Row(Modifier.fillMaxWidth().padding(vertical = 7.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialThemeType.bodyLarge, color = InkStrong)
            Text(detail, style = MaterialThemeType.bodyMedium, color = InkMuted)
        }
        if (accent) StatusDot(Live)
    }
}

@Composable
private fun SettingToggle(label: String, detail: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialThemeType.bodyLarge, color = InkStrong)
            Text(detail, style = MaterialThemeType.bodyMedium, color = InkMuted)
        }
        Switch(
            checked = checked,
            onCheckedChange = onChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = Color.White,
                checkedTrackColor = Accent,
                uncheckedThumbColor = InkMuted,
                uncheckedTrackColor = FillStrong,
                uncheckedBorderColor = Color.Transparent,
            ),
        )
    }
}

@Composable
private fun SectionHeader(title: String, action: String? = null, onAction: () -> Unit = {}) {
    Row(Modifier.fillMaxWidth().padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(title, style = MaterialThemeType.headlineMedium, modifier = Modifier.weight(1f))
        if (action != null) {
            Text(
                action,
                style = MaterialThemeType.labelLarge,
                color = AccentSoft,
                modifier = Modifier.clip(PillShape).clickable(onClick = onAction).padding(horizontal = 10.dp, vertical = 6.dp),
            )
        }
    }
}

@Composable
private fun GlassCard(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier
            .fillMaxWidth()
            .clip(CardShape)
            .background(Plate)
            .border(1.dp, Stroke, CardShape)
            .padding(16.dp),
        content = content,
    )
}

@Composable
private fun PrimaryButton(text: String, onClick: () -> Unit, enabled: Boolean = true) {
    Box(
        Modifier
            .fillMaxWidth()
            .height(48.dp)
            .clip(ControlShape)
            .background(
                if (enabled) Brush.linearGradient(listOf(Accent, Color(0xFF9B7BFF)))
                else Brush.linearGradient(listOf(FillStrong, FillStrong)),
            )
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { Text(text, style = MaterialThemeType.titleMedium, color = Color.White) }
}

@Composable
private fun SmallButton(text: String, onClick: () -> Unit) {
    Box(
        Modifier
            .clip(PillShape)
            .background(FillStrong)
            .border(1.dp, Stroke, PillShape)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 8.dp),
    ) { Text(text, style = MaterialThemeType.labelLarge, color = InkStrong) }
}

@Composable
private fun ActionButton(
    text: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    danger: Boolean = false,
    onClick: () -> Unit,
) {
    Box(
        modifier
            .height(44.dp)
            .clip(ControlShape)
            .background(if (danger) Danger.copy(alpha = 0.12f) else FillStrong)
            .border(1.dp, if (danger) Danger.copy(alpha = 0.35f) else Stroke, ControlShape)
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { Text(text, style = MaterialThemeType.labelLarge, color = if (danger) Danger else InkStrong) }
}

@Composable
private fun StatusDot(color: Color) {
    Box(Modifier.size(8.dp).clip(CircleShape).background(color))
}

@Composable
private fun StatusLine(label: String, value: String) {
    Row(Modifier.fillMaxWidth().padding(vertical = 3.dp)) {
        Text(label, style = MaterialThemeType.bodyMedium, color = InkMuted, modifier = Modifier.weight(1f))
        Text(value, style = MaterialThemeType.bodyLarge, color = InkStrong)
    }
}

@Composable
private fun HorizonField(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    password: Boolean = false,
    imeAction: ImeAction = ImeAction.Next,
    onSend: (() -> Unit)? = null,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = Modifier.fillMaxWidth(),
        placeholder = { Text(placeholder, style = MaterialThemeType.bodyMedium, color = InkFaint) },
        singleLine = true,
        textStyle = MaterialThemeType.bodyLarge.copy(color = InkFull),
        visualTransformation = if (password) PasswordVisualTransformation() else VisualTransformation.None,
        keyboardOptions = KeyboardOptions(imeAction = imeAction),
        keyboardActions = KeyboardActions(onSend = { onSend?.invoke() }),
        shape = ControlShape,
        colors = OutlinedTextFieldDefaults.colors(
            focusedBorderColor = Accent,
            unfocusedBorderColor = Stroke,
            focusedContainerColor = Fill,
            unfocusedContainerColor = Fill,
            cursorColor = Accent,
            focusedTextColor = InkFull,
            unfocusedTextColor = InkFull,
        ),
    )
}
