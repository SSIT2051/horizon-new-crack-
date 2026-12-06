package dev.horizon.android.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import dev.horizon.android.R

val Page = Color(0xFF0A0919)
val Accent = Color(0xFF6B4BFF)
val AccentSoft = Color(0xFF9D8BFF)
val Live = Color(0xFF4ADE80)
val Warn = Color(0xFFF2C46B)
val Danger = Color(0xFFFF8A8A)
val Plate = Color(0xFF14111D).copy(alpha = 0.84f)
val Stroke = Color.White.copy(alpha = 0.09f)
val InkFull = Color.White
val InkStrong = Color.White.copy(alpha = 0.82f)
val InkBody = Color.White.copy(alpha = 0.70f)
val InkMuted = Color.White.copy(alpha = 0.56f)
val InkFaint = Color.White.copy(alpha = 0.38f)
val Fill = Color.White.copy(alpha = 0.07f)
val FillStrong = Color.White.copy(alpha = 0.12f)

val Geist = FontFamily(
    Font(R.font.geist_regular, FontWeight.Normal),
    Font(R.font.geist_medium, FontWeight.Medium),
    Font(R.font.geist_semibold, FontWeight.SemiBold),
)

val Display = FontFamily(
    Font(R.font.bricolage_display_semibold, FontWeight.SemiBold),
    Font(R.font.bricolage_bold, FontWeight.Bold),
)

val CardShape = RoundedCornerShape(20)
val ControlShape = RoundedCornerShape(12)
val PillShape = RoundedCornerShape(10)

private val HorizonTypography = Typography(
    displayLarge = TextStyle(
        fontFamily = Display,
        fontWeight = FontWeight.SemiBold,
        fontSize = 40.sp,
        lineHeight = 42.sp,
        letterSpacing = (-1.2).sp,
        color = InkFull,
    ),
    headlineMedium = TextStyle(
        fontFamily = Display,
        fontWeight = FontWeight.SemiBold,
        fontSize = 28.sp,
        lineHeight = 32.sp,
        letterSpacing = (-0.6).sp,
        color = InkFull,
    ),
    titleLarge = TextStyle(
        fontFamily = Display,
        fontWeight = FontWeight.SemiBold,
        fontSize = 21.sp,
        lineHeight = 26.sp,
        color = InkFull,
    ),
    titleMedium = TextStyle(
        fontFamily = Geist,
        fontWeight = FontWeight.SemiBold,
        fontSize = 15.sp,
        lineHeight = 20.sp,
        color = InkFull,
    ),
    bodyLarge = TextStyle(
        fontFamily = Geist,
        fontWeight = FontWeight.Normal,
        fontSize = 15.sp,
        lineHeight = 22.sp,
        color = InkBody,
    ),
    bodyMedium = TextStyle(
        fontFamily = Geist,
        fontWeight = FontWeight.Normal,
        fontSize = 13.sp,
        lineHeight = 19.sp,
        color = InkBody,
    ),
    labelLarge = TextStyle(
        fontFamily = Geist,
        fontWeight = FontWeight.Medium,
        fontSize = 13.sp,
        lineHeight = 16.sp,
        color = InkFull,
    ),
    labelSmall = TextStyle(
        fontFamily = Geist,
        fontWeight = FontWeight.Medium,
        fontSize = 10.sp,
        lineHeight = 13.sp,
        letterSpacing = 1.3.sp,
        color = InkMuted,
    ),
)

private val HorizonColors = darkColorScheme(
    primary = Accent,
    onPrimary = Color.White,
    primaryContainer = Accent.copy(alpha = 0.22f),
    onPrimaryContainer = InkFull,
    secondary = AccentSoft,
    background = Page,
    onBackground = InkFull,
    surface = Color(0xFF14111D),
    onSurface = InkFull,
    surfaceVariant = Color(0xFF1C1729),
    onSurfaceVariant = InkBody,
    outline = Stroke,
    error = Danger,
)

@Composable
fun HorizonTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = HorizonColors,
        typography = HorizonTypography,
        content = content,
    )
}
