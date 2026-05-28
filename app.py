"""
comacro — Gamepad Macro Recorder & Player
For offline / single-player testing only.

WARNING: Using macros in online or competitive game modes may violate
the game's Terms of Service.  Use responsibly and at your own risk.
"""

import customtkinter as ctk
import tkinter as tk
import pygame
import threading
import json
import os
import sys
import time
from datetime import datetime
from tkinter import filedialog, messagebox

# ============================================================
#  AXIS MAPPING  — Edit these indices to match YOUR controller.
#  Use the "Test Input" button to see which axis is which.
# ============================================================
LT_AXIS_INDEX = 4      # Left Trigger
RT_AXIS_INDEX = 5      # Right Trigger
LX_AXIS_INDEX = 0      # Left Stick  X
LY_AXIS_INDEX = 1      # Left Stick  Y  (inverted automatically)
RX_AXIS_INDEX = 2      # Right Stick X
RY_AXIS_INDEX = 3      # Right Stick Y  (inverted automatically)
# ============================================================

SAMPLE_RATE_MS = 20     # Recording sample interval (milliseconds)


# -------------------------------------------------------------------
#  Path helpers (work both as script and as a frozen PyInstaller exe)
# -------------------------------------------------------------------
def get_base_dir():
    if getattr(sys, "frozen", False):
        return os.path.dirname(sys.executable)
    return os.path.dirname(os.path.abspath(__file__))


def get_profiles_dir():
    d = os.path.join(get_base_dir(), "profiles")
    os.makedirs(d, exist_ok=True)
    return d


def get_asset_path(filename):
    if getattr(sys, "frozen", False) and hasattr(sys, "_MEIPASS"):
        return os.path.join(sys._MEIPASS, "assets", filename)
    return os.path.join(get_base_dir(), "assets", filename)


# -------------------------------------------------------------------
#  vgamepad / ViGEmBus — imported lazily so the GUI can still open
#  and show a friendly error message if the driver is missing.
# -------------------------------------------------------------------
VGAMEPAD_AVAILABLE = False
vg = None
BUTTON_MAP: dict = {}


def _init_vgamepad():
    global VGAMEPAD_AVAILABLE, vg, BUTTON_MAP
    try:
        import vgamepad as _vg
        vg = _vg
        # Test driver connection by allocating a gamepad handle
        pad = vg.VX360Gamepad()
        del pad
        BUTTON_MAP = {
            0:  vg.XUSB_BUTTON.XUSB_GAMEPAD_A,
            1:  vg.XUSB_BUTTON.XUSB_GAMEPAD_B,
            2:  vg.XUSB_BUTTON.XUSB_GAMEPAD_X,
            3:  vg.XUSB_BUTTON.XUSB_GAMEPAD_Y,
            4:  vg.XUSB_BUTTON.XUSB_GAMEPAD_LEFT_SHOULDER,
            5:  vg.XUSB_BUTTON.XUSB_GAMEPAD_RIGHT_SHOULDER,
            6:  vg.XUSB_BUTTON.XUSB_GAMEPAD_BACK,
            7:  vg.XUSB_BUTTON.XUSB_GAMEPAD_START,
            8:  vg.XUSB_BUTTON.XUSB_GAMEPAD_LEFT_THUMB,
            9:  vg.XUSB_BUTTON.XUSB_GAMEPAD_RIGHT_THUMB,
        }
        VGAMEPAD_AVAILABLE = True
    except Exception:
        VGAMEPAD_AVAILABLE = False


_init_vgamepad()


# ===================================================================
#  Main Application
# ===================================================================
class CoMacro(ctk.CTk):
    """Modern dark-themed macro recorder / player with Gamepad Tester visualizer."""

    def __init__(self):
        super().__init__()

        # ---- Window --------------------------------------------------------
        self.title("comacro")
        self.geometry("960x700")
        self.minsize(830, 620)
        self.configure(fg_color="#121214")
        ctk.set_appearance_mode("dark")
        ctk.set_default_color_theme("blue")
        
        icon_path = get_asset_path("icon.ico")
        if os.path.exists(icon_path):
            try:
                self.iconbitmap(icon_path)
            except Exception:
                pass

        # ---- State ---------------------------------------------------------
        self.joystick: pygame.joystick.JoystickType | None = None
        self.frames: list[dict] = []
        self.recording = False
        self.playing = False
        self.record_stop = threading.Event()
        self.play_stop = threading.Event()
        self.record_thread: threading.Thread | None = None
        self.play_thread: threading.Thread | None = None

        # ---- Pygame --------------------------------------------------------
        try:
            pygame.init()
            pygame.joystick.init()
        except Exception as exc:
            messagebox.showerror("Pygame Error",
                                 f"Could not initialise pygame:\n{exc}")

        # ---- Build UI ------------------------------------------------------
        if not VGAMEPAD_AVAILABLE:
            self._build_driver_warning_gui()
        else:
            self._build_main_gui()

        # ---- Graceful close ------------------------------------------------
        self.protocol("WM_DELETE_WINDOW", self._on_close)

    # ================================================================
    #  GUI Layout
    # ================================================================
    def _build_driver_warning_gui(self):
        # Clear existing widgets if any
        for widget in self.winfo_children():
            widget.destroy()
            
        self.title("comacro — Sürücü Eksik")
        self.geometry("560x410")
        
        # Frame
        frame = ctk.CTkFrame(self, fg_color="transparent")
        frame.pack(fill="both", expand=True, padx=20, pady=20)
        
        ctk.CTkLabel(
            frame, text="⚠️ ViGEmBus Sürücüsü Bulunamadı",
            font=ctk.CTkFont(size=20, weight="bold"),
            text_color="#ff5555"
        ).pack(pady=(25, 10))
        
        ctk.CTkLabel(
            frame,
            text="Makroları sanal gamepad üzerinden oynatabilmek (Replay) için sisteminizde ViGEmBus sürücüsünün kurulu olması gereklidir.",
            font=ctk.CTkFont(size=13),
            wraplength=450,
            text_color="gray85"
        ).pack(pady=10)
        
        ctk.CTkLabel(
            frame,
            text="Lütfen kurulum paketindeki sürücüyü yükleyin veya aşağıdaki butona tıklayarak yerel sürücü yükleyicisini başlatın.",
            font=ctk.CTkFont(size=12),
            wraplength=450,
            text_color="gray70"
        ).pack(pady=5)
        
        # Buttons
        btn_install = ctk.CTkButton(
            frame, text="🔧 Sürücü Yükleyicisini Başlat",
            fg_color="#3d2112", hover_color="#5e321b",
            border_color="#e67e22", border_width=1, corner_radius=10,
            text_color="#fcefe2",
            command=self._install_driver_local
        )
        btn_install.pack(pady=(15, 8), ipadx=10, ipady=4)
        
        btn_retry = ctk.CTkButton(
            frame, text="🔄 Sürücüyü Tekrar Kontrol Et ve Başlat",
            fg_color="#183c22", hover_color="#245c34",
            border_color="#38bf55", border_width=1, corner_radius=10,
            text_color="#e2fce6",
            command=self._retry_driver_check
        )
        btn_retry.pack(pady=5, ipadx=10, ipady=4)
        
        btn_skip = ctk.CTkButton(
            frame, text="➡️ Sürücü Olmadan Devam Et (Yalnızca Kayıt)",
            fg_color="#222226", hover_color="#333339",
            border_color="#555555", border_width=1, corner_radius=10,
            text_color="#e2e2e6",
            command=self._skip_driver_check
        )
        btn_skip.pack(pady=5)

        ctk.CTkLabel(
            frame, text="by ardakin",
            font=ctk.CTkFont(size=11, slant="italic"), text_color="#00f0ff"
        ).pack(side="bottom", pady=(5, 0))

    def _install_driver_local(self):
        import ctypes
        installer_path = os.path.join(get_base_dir(), "ViGEmBus_1.22.0_x64_x86_arm64.exe")
        if os.path.exists(installer_path):
            try:
                ctypes.windll.shell32.ShellExecuteW(
                    None, "runas", installer_path, None, None, 1)
            except Exception as e:
                messagebox.showerror("Hata", f"Yükleyici başlatılamadı:\n{e}")
        else:
            messagebox.showerror(
                "Yükleyici Bulunamadı",
                f"Sürücü yükleme dosyası bulunamadı:\n{installer_path}\n\nLütfen uygulamayı Setup ile tekrar kurun veya sürücüyü manuel yükleyin.")

    def _retry_driver_check(self):
        _init_vgamepad()
        if VGAMEPAD_AVAILABLE:
            for widget in self.winfo_children():
                widget.destroy()
            self._build_main_gui()
        else:
            messagebox.showwarning(
                "Sürücü Bulunamadı",
                "ViGEmBus sürücüsü hala algılanamadı.\n\nYükleme yaptıysanız bilgisayarınızı yeniden başlatmanız gerekebilir.")

    def _skip_driver_check(self):
        for widget in self.winfo_children():
            widget.destroy()
        self._build_main_gui()

    def _build_main_gui(self):
        self.geometry("960x700")
        self.title("comacro")
        self._build_gui()
        
        if not VGAMEPAD_AVAILABLE:
            self.btn_play.configure(
                state="disabled", 
                fg_color="#183c22", hover_color="#245c34", 
                border_color="#38bf55", border_width=1)
            self._set_status("Sürücü Eksik - Oynatma Devre Dışı", "#ff5555")
            
        self._start_hotkey_listener()
        self._poll_input()

    def _build_gui(self):
        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(2, weight=1)

        # ---------- Header ----------
        hdr = ctk.CTkFrame(self, fg_color="transparent")
        hdr.grid(row=0, column=0, sticky="ew", padx=20, pady=(15, 5))
        
        # Load and display logo image
        logo_path = get_asset_path("icon.png")
        if os.path.exists(logo_path):
            from PIL import Image
            try:
                pil_logo = Image.open(logo_path)
                self.logo_img = ctk.CTkImage(light_image=pil_logo, dark_image=pil_logo, size=(56, 56))
                ctk.CTkLabel(hdr, text="", image=self.logo_img).pack(side="left", padx=(0, 10))
            except Exception:
                pass
                
        ctk.CTkLabel(
            hdr, text="comacro",
            font=ctk.CTkFont(size=26, weight="bold"),
        ).pack(side="left")
        ctk.CTkLabel(
            hdr, text="v1.0.0",
            font=ctk.CTkFont(size=11), text_color="gray55",
        ).pack(side="left", padx=(10, 0), pady=(7, 0))
        ctk.CTkLabel(
            hdr, text="by ardakin",
            font=ctk.CTkFont(size=12, slant="italic"), text_color="#00f0ff",
        ).pack(side="right", padx=10, pady=(7, 0))

        # ---------- Controls ----------
        ctrl = ctk.CTkFrame(self, fg_color="transparent")
        ctrl.grid(row=1, column=0, sticky="ew", padx=20, pady=8)
        ctrl.grid_columnconfigure(1, weight=1)

        # Profile name
        ctk.CTkLabel(ctrl, text="Profile:",
                     font=ctk.CTkFont(size=13)).grid(
            row=0, column=0, padx=(15, 6), pady=8, sticky="w")
        self.profile_entry = ctk.CTkEntry(
            ctrl, placeholder_text="my_macro")
        self.profile_entry.grid(
            row=0, column=1, columnspan=3, padx=(0, 15), pady=8, sticky="ew")

        # Gamepad label
        self.gp_label = ctk.CTkLabel(
            ctrl, text="Gamepad: none",
            font=ctk.CTkFont(size=12), text_color="gray55")
        self.gp_label.grid(
            row=1, column=0, columnspan=4, padx=15, pady=(0, 4), sticky="w")

        # ---- Button row 1 ----
        r1 = ctk.CTkFrame(ctrl, fg_color="transparent")
        r1.grid(row=2, column=0, columnspan=4, padx=10, pady=3, sticky="ew")

        self.btn_refresh = ctk.CTkButton(
            r1, text="🔄 Refresh Gamepads",
            command=self.refresh_gamepads,
            fg_color="#182c4d", hover_color="#24457a",
            border_color="#3874bf", border_width=1, corner_radius=10,
            text_color="#e2eafc", width=170)
        self.btn_refresh.pack(side="left", padx=4, pady=4)

        self.btn_rec = ctk.CTkButton(
            r1, text="⏺  Start Recording",
            command=self.start_recording,
            fg_color="#451818", hover_color="#6e2525",
            border_color="#bf3838", border_width=1, corner_radius=10,
            text_color="#ffebeb", width=170)
        self.btn_rec.pack(side="left", padx=4, pady=4)

        self.btn_stoprec = ctk.CTkButton(
            r1, text="⏹  Stop Recording",
            command=self.stop_recording,
            fg_color="#2a1e1e", hover_color="#3d2c2c",
            border_color="#6e3c3c", border_width=1, corner_radius=10,
            text_color="#ffd6d6", width=160, state="disabled")
        self.btn_stoprec.pack(side="left", padx=4, pady=4)

        self.btn_test = ctk.CTkButton(
            r1, text="🧪 Test Input",
            command=self.test_input,
            fg_color="#2d184d", hover_color="#45247a",
            border_color="#8038bf", border_width=1, corner_radius=10,
            text_color="#eae2fc", width=120)
        self.btn_test.pack(side="left", padx=4, pady=4)

        # ---- Button row 2 ----
        r2 = ctk.CTkFrame(ctrl, fg_color="transparent")
        r2.grid(row=3, column=0, columnspan=4, padx=10, pady=3, sticky="ew")

        self.btn_play = ctk.CTkButton(
            r2, text="▶  Play Loop",
            command=self.start_playback,
            fg_color="#183c22", hover_color="#245c34",
            border_color="#38bf55", border_width=1, corner_radius=10,
            text_color="#e2fce6", width=140)
        self.btn_play.pack(side="left", padx=4, pady=4)

        self.btn_stopplay = ctk.CTkButton(
            r2, text="⏹  Stop Playback",
            command=self.stop_playback,
            fg_color="#1a2b1e", hover_color="#294530",
            border_color="#3b8c4c", border_width=1, corner_radius=10,
            text_color="#d6ffd8", width=150, state="disabled")
        self.btn_stopplay.pack(side="left", padx=4, pady=4)

        self.btn_save = ctk.CTkButton(
            r2, text="💾 Save Profile",
            command=self.save_profile,
            fg_color="#3d2c14", hover_color="#5e441f",
            border_color="#bf9438", border_width=1, corner_radius=10,
            text_color="#fcf6e2", width=140)
        self.btn_save.pack(side="left", padx=4, pady=4)

        self.btn_load = ctk.CTkButton(
            r2, text="📂 Load Profile",
            command=self.load_profile,
            fg_color="#3d2c14", hover_color="#5e441f",
            border_color="#bf9438", border_width=1, corner_radius=10,
            text_color="#fcf6e2", width=140)
        self.btn_load.pack(side="left", padx=4, pady=4)

        # Status
        self.status_var = ctk.StringVar(value="Status: Ready")
        self.status_lbl = ctk.CTkLabel(
            ctrl, textvariable=self.status_var,
            font=ctk.CTkFont(size=13, weight="bold"),
            text_color="#4da6ff")
        self.status_lbl.grid(
            row=4, column=0, columnspan=4, padx=15, pady=(5, 2), sticky="w")

        # Hotkey hints
        ctk.CTkLabel(
            ctrl,
            text="Hotkeys:   F8 = Record ⏺/⏹   "
                 "F9 = Play ▶/⏹   ESC = Emergency Stop",
            font=ctk.CTkFont(size=11), text_color="gray45",
        ).grid(row=5, column=0, columnspan=4, padx=15, pady=(0, 8), sticky="w")

        # ---------- Animated Gamepad Layout ----------
        live = ctk.CTkFrame(self, fg_color="transparent")
        live.grid(row=2, column=0, sticky="nsew", padx=20, pady=(4, 15))
        live.grid_columnconfigure(0, weight=1)
        live.grid_rowconfigure(1, weight=1)

        self.tester_title_lbl = ctk.CTkLabel(
            live, text="Gamepad Tester Layout",
            font=ctk.CTkFont(size=14, weight="bold"),
        )
        self.tester_title_lbl.grid(row=0, column=0, padx=15, pady=(10, 2), sticky="w")

        # Canvas container
        self.canvas_frame = tk.Frame(live, bg="#1a1a24")
        self.canvas_frame.grid(row=1, column=0, padx=15, pady=(0, 5), sticky="nsew")
        self.canvas_frame.grid_columnconfigure(0, weight=1)
        
        self.canvas = tk.Canvas(self.canvas_frame, width=620, height=240, bg="#1a1a24", highlightthickness=0)
        self.canvas.pack(pady=5, anchor="center")

        # Frame counter
        self.frames_lbl = ctk.CTkLabel(
            live, text="Recorded frames: 0",
            font=ctk.CTkFont(size=12), text_color="gray55")
        self.frames_lbl.grid(
            row=2, column=0, padx=15, pady=(0, 8), sticky="w")

        self._init_gamepad_drawings()

    def _init_gamepad_drawings(self):
        # ----------------------------------------------------
        #  Left Side: Numeric values grid & stick indicators
        # ----------------------------------------------------
        # Controller Title Info
        self.title_text = self.canvas.create_text(30, 20, text="Windows için Xbox 360 Denetleyicisi", fill="white", font=("Segoe UI", 13, "bold"), anchor="w")
        self.sub_text = self.canvas.create_text(30, 35, text="STANDARD GAMEPAD", fill="#88c0d0", font=("Segoe UI", 8), anchor="w")
        
        # Grid settings
        col_xs = [30, 85, 140, 195, 250, 305]
        self.btn_grid_vals = []
        self.btn_grid_lbls = []
        
        BUTTON_NAMES = ["A", "B", "X", "Y", "LB", "RB", "BACK", "START", "LSB", "RSB", "LT", "RT"]
        
        # Draw buttons grid with button names
        for i in range(12):
            col = i % 6
            row = i // 6
            x = col_xs[col]
            y = 65 + (row * 40)
            
            # Column Separator Line
            self.canvas.create_line(x - 6, y - 12, x - 6, y + 18, fill="#2e3440")
            
            # Label
            lbl = self.canvas.create_text(x, y - 10, text=BUTTON_NAMES[i], fill="#7f8c8d", font=("Segoe UI", 8, "bold"), anchor="w")
            self.btn_grid_lbls.append(lbl)
            
            # Value
            val = self.canvas.create_text(x, y + 6, text="0.00", fill="#d8dee9", font=("Consolas", 10, "bold"), anchor="w")
            self.btn_grid_vals.append(val)

        # L STICK / R STICK labels and crosshair indicators
        self.canvas.create_text(30, 145, text="L STICK", fill="#8888aa", font=("Segoe UI", 8, "bold"), anchor="w")
        self.canvas.create_text(30, 160, text="AXIS 0", fill="#7f8c8d", font=("Segoe UI", 7), anchor="w")
        self.axis0_val = self.canvas.create_text(30, 172, text="0.00000", fill="white", font=("Consolas", 9), anchor="w")
        self.canvas.create_text(30, 190, text="AXIS 1", fill="#7f8c8d", font=("Segoe UI", 7), anchor="w")
        self.axis1_val = self.canvas.create_text(30, 202, text="0.00000", fill="white", font=("Consolas", 9), anchor="w")
        
        # L STICK Circle Graphic
        self.canvas.create_oval(115, 145, 175, 205, outline="#4c566a", width=1)
        self.canvas.create_line(145, 145, 145, 205, fill="#2e3440", dash=(2, 2))
        self.canvas.create_line(115, 175, 175, 175, fill="#2e3440", dash=(2, 2))
        self.ls_dot = self.canvas.create_oval(142, 172, 148, 178, fill="#00f0ff", outline="")

        self.canvas.create_text(230, 145, text="R STICK", fill="#8888aa", font=("Segoe UI", 8, "bold"), anchor="w")
        self.canvas.create_text(230, 160, text="AXIS 2", fill="#7f8c8d", font=("Segoe UI", 7), anchor="w")
        self.axis2_val = self.canvas.create_text(230, 172, text="0.00000", fill="white", font=("Consolas", 9), anchor="w")
        self.canvas.create_text(230, 190, text="AXIS 3", fill="#7f8c8d", font=("Segoe UI", 7), anchor="w")
        self.axis3_val = self.canvas.create_text(230, 202, text="0.00000", fill="white", font=("Consolas", 9), anchor="w")
        
        # R STICK Circle Graphic
        self.canvas.create_oval(315, 145, 375, 205, outline="#4c566a", width=1)
        self.canvas.create_line(345, 145, 345, 205, fill="#2e3440", dash=(2, 2))
        self.canvas.create_line(315, 175, 375, 175, fill="#2e3440", dash=(2, 2))
        self.rs_dot = self.canvas.create_oval(342, 172, 348, 178, fill="#00f0ff", outline="")

        # ----------------------------------------------------
        #  Right Side: Vector D-pad Visualizer
        # ----------------------------------------------------
        self.canvas.create_text(450, 145, text="D-PAD", fill="#8888aa", font=("Segoe UI", 8, "bold"), anchor="w")
        self.canvas.create_text(450, 160, text="HAT 0", fill="#7f8c8d", font=("Segoe UI", 7), anchor="w")
        self.dpad_val = self.canvas.create_text(450, 172, text="(0, 0)", fill="white", font=("Consolas", 9), anchor="w")

        cx = 545
        cy = 175
        
        self.dpad_u = self.canvas.create_rectangle(cx - 8, cy - 25, cx + 8, cy - 8, fill="#2e3440", outline="#4c566a")
        self.dpad_d = self.canvas.create_rectangle(cx - 8, cy + 8, cx + 8, cy + 25, fill="#2e3440", outline="#4c566a")
        self.dpad_l = self.canvas.create_rectangle(cx - 25, cy - 8, cx - 8, cy + 8, fill="#2e3440", outline="#4c566a")
        self.dpad_r = self.canvas.create_rectangle(cx + 8, cy - 8, cx + 25, cy + 8, fill="#2e3440", outline="#4c566a")
        self.dpad_c = self.canvas.create_rectangle(cx - 8, cy - 8, cx + 8, cy + 8, fill="#2e3440", outline="#2e3440")

    def _update_visualizer_from_state(self, buttons, axes, hats):
        try:
            # Face buttons
            def get_btn(idx):
                return buttons[idx] if idx < len(buttons) else 0

            # Get LT/RT values
            lt = axes[LT_AXIS_INDEX] if LT_AXIS_INDEX < len(axes) else -1.0
            rt = axes[RT_AXIS_INDEX] if RT_AXIS_INDEX < len(axes) else -1.0
            lt_norm = (lt + 1.0) / 2.0
            rt_norm = (rt + 1.0) / 2.0

            # Build value lists for the grid
            grid_vals = [
                get_btn(0), get_btn(1), get_btn(2), get_btn(3),
                get_btn(4), get_btn(5), get_btn(6), get_btn(7),
                get_btn(8), get_btn(9), lt_norm, rt_norm
            ]

            # Update Grid Display Text
            for i, val in enumerate(grid_vals):
                self.canvas.itemconfig(self.btn_grid_vals[i], text=f"{val:.2f}")
                if val > 0.15:
                    self.canvas.itemconfig(self.btn_grid_vals[i], fill="#00f0ff")
                    self.canvas.itemconfig(self.btn_grid_lbls[i], fill="#00f0ff")
                else:
                    self.canvas.itemconfig(self.btn_grid_vals[i], fill="#d8dee9")
                    self.canvas.itemconfig(self.btn_grid_lbls[i], fill="#7f8c8d")

            # ---------------------
            # Update Vector Overlays
            # ---------------------
            # D-pad (Hats)
            dpad_u_fill, dpad_u_out = "#2e3440", "#4c566a"
            dpad_d_fill, dpad_d_out = "#2e3440", "#4c566a"
            dpad_l_fill, dpad_l_out = "#2e3440", "#4c566a"
            dpad_r_fill, dpad_r_out = "#2e3440", "#4c566a"
            
            hat_text = "(0, 0)"
            if hats:
                hx, hy = hats[0]
                dirs = []
                if hy == 1:
                    dpad_u_fill = dpad_u_out = "#00f0ff"
                    dirs.append("UP")
                elif hy == -1:
                    dpad_d_fill = dpad_d_out = "#00f0ff"
                    dirs.append("DOWN")
                if hx == -1:
                    dpad_l_fill = dpad_l_out = "#00f0ff"
                    dirs.append("LEFT")
                elif hx == 1:
                    dpad_r_fill = dpad_r_out = "#00f0ff"
                    dirs.append("RIGHT")
                
                if dirs:
                    hat_text = "-".join(dirs)
                else:
                    hat_text = f"({hx}, {hy})"
            
            self.canvas.itemconfig(self.dpad_u, fill=dpad_u_fill, outline=dpad_u_out)
            self.canvas.itemconfig(self.dpad_d, fill=dpad_d_fill, outline=dpad_d_out)
            self.canvas.itemconfig(self.dpad_l, fill=dpad_l_fill, outline=dpad_l_out)
            self.canvas.itemconfig(self.dpad_r, fill=dpad_r_fill, outline=dpad_r_out)
            self.canvas.itemconfig(self.dpad_val, text=hat_text, fill="#00f0ff" if hat_text != "(0, 0)" else "white")

            # Joysticks Axes
            lx = axes[LX_AXIS_INDEX] if LX_AXIS_INDEX < len(axes) else 0.0
            ly = axes[LY_AXIS_INDEX] if LY_AXIS_INDEX < len(axes) else 0.0
            rx = axes[RX_AXIS_INDEX] if RX_AXIS_INDEX < len(axes) else 0.0
            ry = axes[RY_AXIS_INDEX] if RY_AXIS_INDEX < len(axes) else 0.0

            # Update stick dot coordinates on left side circles (deflection 24 pixels max)
            self.canvas.coords(self.ls_dot, 145 + int(lx * 24) - 3, 175 + int(ly * 24) - 3, 145 + int(lx * 24) + 3, 175 + int(ly * 24) + 3)
            self.canvas.coords(self.rs_dot, 345 + int(rx * 24) - 3, 175 + int(ry * 24) - 3, 345 + int(rx * 24) + 3, 175 + int(ry * 24) + 3)

            # Update Left Stick text values
            self.canvas.itemconfig(self.axis0_val, text=f"{lx:+.5f}")
            self.canvas.itemconfig(self.axis1_val, text=f"{ly:+.5f}")
            self.canvas.itemconfig(self.axis2_val, text=f"{rx:+.5f}")
            self.canvas.itemconfig(self.axis3_val, text=f"{ry:+.5f}")
            
            # Highlight texts if sticks deflected
            self.canvas.itemconfig(self.axis0_val, fill="#00f0ff" if abs(lx) > 0.05 else "white")
            self.canvas.itemconfig(self.axis1_val, fill="#00f0ff" if abs(ly) > 0.05 else "white")
            self.canvas.itemconfig(self.axis2_val, fill="#00f0ff" if abs(rx) > 0.05 else "white")
            self.canvas.itemconfig(self.axis3_val, fill="#00f0ff" if abs(ry) > 0.05 else "white")
            
        except Exception:
            pass

    # ================================================================
    #  Gamepad Helpers
    # ================================================================
    def refresh_gamepads(self):
        """Re-scan for connected gamepads via pygame."""
        pygame.joystick.quit()
        pygame.joystick.init()
        count = pygame.joystick.get_count()
        if count == 0:
            self.joystick = None
            self.gp_label.configure(
                text="Gamepad: none detected", text_color="#ff6b6b")
            self._set_status("No gamepad found", "#ff6b6b")
            return
        self.joystick = pygame.joystick.Joystick(0)
        self.joystick.init()
        name = self.joystick.get_name()
        lower_name = name.lower()
        is_ps = any(k in lower_name for k in ["playstation", "dualshock", "dualsense", "ps4", "ps5", "wireless controller", "sony"])
        if "xbox" in lower_name:
            is_ps = False
            
        if is_ps:
            self.canvas.itemconfig(self.sub_text, text="PLAYSTATION CONTROLLER")
            ps_names = ["✖", "⭕", "■", "▲", "L1", "R1", "SHARE", "OPTIONS", "L3", "R3", "L2", "R2"]
            for i, lbl_id in enumerate(self.btn_grid_lbls):
                self.canvas.itemconfig(lbl_id, text=ps_names[i])
        else:
            self.canvas.itemconfig(self.sub_text, text="STANDARD GAMEPAD")
            xbox_names = ["A", "B", "X", "Y", "LB", "RB", "BACK", "START", "LSB", "RSB", "LT", "RT"]
            for i, lbl_id in enumerate(self.btn_grid_lbls):
                self.canvas.itemconfig(lbl_id, text=xbox_names[i])
                
        self.gp_label.configure(
            text=f"Gamepad: {name}", text_color="#6bff6b")
        self._set_status(f"Gamepad connected — {name}", "#6bff6b")
        self.canvas.itemconfig(self.title_text, text=name)

    def _ensure_joystick(self) -> bool:
        if self.joystick is None:
            self.refresh_gamepads()
        if self.joystick is None:
            messagebox.showwarning(
                "No Gamepad",
                "No gamepad detected.\n"
                "Connect an Xbox controller and press Refresh Gamepads.")
            return False
        return True

    # ================================================================
    #  Recording
    # ================================================================
    def start_recording(self):
        if self.recording:
            return
        if not self._ensure_joystick():
            return
        self.frames.clear()
        self.record_stop.clear()
        self.recording = True
        self.btn_rec.configure(state="disabled")
        self.btn_stoprec.configure(
            state="normal", 
            fg_color="#451818", hover_color="#6e2525", 
            border_color="#bf3838", border_width=1)
        self._set_status("Recording\u2026", "#ff5555")
        self.record_thread = threading.Thread(
            target=self._record_loop, daemon=True)
        self.record_thread.start()

    def stop_recording(self):
        if not self.recording:
            return
        self.record_stop.set()
        self.recording = False
        self.btn_rec.configure(state="normal")
        self.btn_stoprec.configure(
            state="disabled", 
            fg_color="#2a1e1e", hover_color="#3d2c2c", 
            border_color="#6e3c3c", border_width=1)
        n = len(self.frames)
        self._set_status(f"Stopped \u2014 {n} frames captured", "#4da6ff")
        self.frames_lbl.configure(text=f"Recorded frames: {n}")

    def _record_loop(self):
        """Background thread: samples gamepad at SAMPLE_RATE_MS intervals."""
        origin = time.perf_counter()
        while not self.record_stop.is_set():
            pygame.event.pump()
            js = self.joystick
            if js is None:
                break
            buttons = [js.get_button(i) for i in range(js.get_numbuttons())]
            axes = [round(js.get_axis(i), 5) for i in range(js.get_numaxes())]
            hats = [js.get_hat(i) for i in range(js.get_numhats())]
            ts = round(time.perf_counter() - origin, 6)
            self.frames.append({
                "timestamp": ts,
                "buttons":   buttons,
                "axes":      axes,
                "hats":      hats,
            })
            # Update counter on the UI thread
            count = len(self.frames)
            self.after(0, lambda c=count: self.frames_lbl.configure(
                text=f"Recorded frames: {c}"))
            self.record_stop.wait(SAMPLE_RATE_MS / 1000.0)

    # ================================================================
    #  Playback
    # ================================================================
    def start_playback(self):
        if self.playing:
            return
        if not self.frames:
            messagebox.showwarning(
                "Nothing to Play",
                "Record or load a profile first.")
            return
        if not VGAMEPAD_AVAILABLE:
            messagebox.showerror(
                "ViGEmBus Missing",
                "vgamepad / ViGEmBus driver is not installed.\n\n"
                "Please install ViGEmBus from:\n"
                "https://github.com/ViGEm/ViGEmBus/releases\n\n"
                "Then restart the application.")
            return

        self.play_stop.clear()
        self.playing = True
        self.btn_play.configure(state="disabled")
        self.btn_stopplay.configure(
            state="normal", 
            fg_color="#451818", hover_color="#6e2525", 
            border_color="#bf3838", border_width=1)
        self._set_status("Playing loop\u2026", "#55ff55")
        self.play_thread = threading.Thread(
            target=self._play_loop, daemon=True)
        self.play_thread.start()

    def stop_playback(self):
        if not self.playing:
            return
        self.play_stop.set()
        self.playing = False
        self.btn_play.configure(state="normal")
        self.btn_stopplay.configure(
            state="disabled", 
            fg_color="#1a2b1e", hover_color="#294530", 
            border_color="#3b8c4c", border_width=1)
        self._set_status("Playback stopped", "#4da6ff")

    def _play_loop(self):
        """Background thread: replays frames in an infinite loop."""
        try:
            pad = vg.VX360Gamepad()
        except Exception as exc:
            self.after(0, lambda: messagebox.showerror(
                "vgamepad Error",
                f"Could not create virtual Xbox 360 controller:\n{exc}\n\n"
                "Make sure ViGEmBus is installed and the system was rebooted."))
            self.after(0, self.stop_playback)
            return

        try:
            while not self.play_stop.is_set():
                loop_origin = time.perf_counter()
                for frame in self.frames:
                    if self.play_stop.is_set():
                        break
                    self._apply_frame(pad, frame)
                    # Update animated visualizer on the UI thread
                    buttons = frame.get("buttons", [])
                    axes = frame.get("axes", [])
                    hats = frame.get("hats", [])
                    self.after(0, lambda b=buttons, a=axes, h=hats: self._update_visualizer_from_state(b, a, h))
                    
                    # Wait until this frame's scheduled time
                    target_time = loop_origin + frame["timestamp"]
                    remaining = target_time - time.perf_counter()
                    if remaining > 0:
                        self.play_stop.wait(remaining)
        finally:
            # Always reset the virtual gamepad on exit
            try:
                pad.reset()
                pad.update()
            except Exception:
                pass

    @staticmethod
    def _apply_frame(pad, frame: dict):
        """Push a single frame's state to the virtual gamepad."""
        buttons = frame.get("buttons", [])
        axes = frame.get("axes", [])
        hats = frame.get("hats", [])

        pad.reset()

        # Digital buttons
        for idx, pressed in enumerate(buttons):
            if pressed and idx in BUTTON_MAP:
                pad.press_button(button=BUTTON_MAP[idx])

        # D-pad (Hats)
        if hats:
            hx, hy = hats[0] # assume first hat is D-pad
            if hy == 1:
                pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_UP)
            elif hy == -1:
                pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_DOWN)
            if hx == -1:
                pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_LEFT)
            elif hx == 1:
                pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_RIGHT)

        # Left stick  (Y inverted)
        lx = axes[LX_AXIS_INDEX] if LX_AXIS_INDEX < len(axes) else 0.0
        ly = axes[LY_AXIS_INDEX] if LY_AXIS_INDEX < len(axes) else 0.0
        pad.left_joystick_float(x_value_float=lx, y_value_float=-ly)

        # Right stick (Y inverted)
        rx = axes[RX_AXIS_INDEX] if RX_AXIS_INDEX < len(axes) else 0.0
        ry = axes[RY_AXIS_INDEX] if RY_AXIS_INDEX < len(axes) else 0.0
        pad.right_joystick_float(x_value_float=rx, y_value_float=-ry)

        # Triggers  (pygame  -1 … +1  →  vgamepad  0 … 255)
        def _trigger(axis_idx):
            if axis_idx < len(axes):
                raw = axes[axis_idx]
                return int(max(0, min(255, (raw + 1.0) / 2.0 * 255)))
            return 0

        pad.left_trigger(value=_trigger(LT_AXIS_INDEX))
        pad.right_trigger(value=_trigger(RT_AXIS_INDEX))

        pad.update()

    # ================================================================
    #  Profile Save / Load
    # ================================================================
    def save_profile(self):
        name = self.profile_entry.get().strip()
        if not name:
            messagebox.showwarning("Profile Name",
                                   "Enter a profile name first.")
            return
        if not self.frames:
            messagebox.showwarning("No Data",
                                   "Nothing to save — record something first.")
            return

        profile = {
            "profile_name": name,
            "created_at":   datetime.now().isoformat(),
            "sample_rate":  SAMPLE_RATE_MS,
            "frames":       self.frames,
        }
        path = os.path.join(get_profiles_dir(), f"{name}.json")
        try:
            with open(path, "w", encoding="utf-8") as fh:
                json.dump(profile, fh, indent=2)
            self._set_status(f"Profile saved \u2192 {name}.json", "#4da6ff")
        except Exception as exc:
            messagebox.showerror("Save Error",
                                 f"Could not save profile:\n{exc}")

    def load_profile(self):
        path = filedialog.askopenfilename(
            initialdir=get_profiles_dir(),
            title="Load Profile",
            filetypes=[("JSON files", "*.json"), ("All files", "*.*")],
        )
        if not path:
            return
        try:
            with open(path, "r", encoding="utf-8") as fh:
                data = json.load(fh)
        except json.JSONDecodeError:
            messagebox.showerror("Load Error",
                                 "Selected file is not valid JSON.")
            return
        except Exception as exc:
            messagebox.showerror("Load Error",
                                 f"Could not load profile:\n{exc}")
            return

        self.frames = data.get("frames", [])
        pname = data.get("profile_name",
                         os.path.splitext(os.path.basename(path))[0])
        self.profile_entry.delete(0, "end")
        self.profile_entry.insert(0, pname)
        n = len(self.frames)
        self.frames_lbl.configure(text=f"Recorded frames: {n}")
        self._set_status(f"Loaded: {pname}  ({n} frames)", "#4da6ff")

    # ================================================================
    #  Test Input
    # ================================================================
    def test_input(self):
        """Show a snapshot of every button and axis on the connected pad."""
        if not self._ensure_joystick():
            return
        pygame.event.pump()
        js = self.joystick
        lines = [
            f"Controller : {js.get_name()}",
            f"Buttons    : {js.get_numbuttons()}",
            f"Axes       : {js.get_numaxes()}",
            "",
        ]
        btn_names = [
            "A", "B", "X", "Y", "LB", "RB",
            "BACK", "START", "L3", "R3",
        ]
        for i in range(js.get_numbuttons()):
            label = btn_names[i] if i < len(btn_names) else f"Btn{i}"
            state = "PRESSED" if js.get_button(i) else "-"
            lines.append(f"  Button {i:>2} ({label:>5}): {state}")
        lines.append("")
        ax_labels = {
            LX_AXIS_INDEX: "LX", LY_AXIS_INDEX: "LY",
            RX_AXIS_INDEX: "RX", RY_AXIS_INDEX: "RY",
            LT_AXIS_INDEX: "LT", RT_AXIS_INDEX: "RT",
        }
        for i in range(js.get_numaxes()):
            label = ax_labels.get(i, f"Ax{i}")
            lines.append(f"  Axis  {i:>2} ({label:>4}): {js.get_axis(i):+.4f}")
        
        lines.append("")
        for i in range(js.get_numhats()):
            lines.append(f"  D-pad {i:>2}       : {js.get_hat(i)}")
            
        messagebox.showinfo("Gamepad Snapshot", "\n".join(lines))

    # ================================================================
    #  Live Input Polling  (runs on the main thread via .after)
    # ================================================================
    def _poll_input(self):
        if self.joystick is not None and not self.playing:
            try:
                pygame.event.pump()
                js = self.joystick
                buttons = [js.get_button(i) for i in range(js.get_numbuttons())]
                axes = [js.get_axis(i) for i in range(js.get_numaxes())]
                hats = [js.get_hat(i) for i in range(js.get_numhats())]
                self._update_visualizer_from_state(buttons, axes, hats)
            except Exception:
                pass  # gamepad may have been disconnected

        # Schedule next poll (≈20 Hz for display)
        self.after(50, self._poll_input)

    # ================================================================
    #  Global Hotkeys  (pynput)
    # ================================================================
    def _start_hotkey_listener(self):
        from pynput.keyboard import Key, Listener

        def _on_press(key):
            try:
                if key == Key.f8:
                    self.after(0, self._toggle_record)
                elif key == Key.f9:
                    self.after(0, self._toggle_play)
                elif key == Key.esc:
                    self.after(0, self._emergency_stop)
            except Exception:
                pass

        listener = Listener(on_press=_on_press)
        listener.daemon = True
        listener.start()

    def _toggle_record(self):
        if self.recording:
            self.stop_recording()
        else:
            self.start_recording()

    def _toggle_play(self):
        if self.playing:
            self.stop_playback()
        else:
            self.start_playback()

    def _emergency_stop(self):
        if self.playing:
            self.stop_playback()
        if self.recording:
            self.stop_recording()

    # ================================================================
    #  Utilities
    # ================================================================
    def _set_status(self, text: str, color: str = "#4da6ff"):
        self.status_var.set(f"Status: {text}")
        self.status_lbl.configure(text_color=color)

    def _on_close(self):
        if self.playing:
            self.stop_playback()
        if self.recording:
            self.stop_recording()
        try:
            pygame.quit()
        except Exception:
            pass
        self.destroy()


# ===================================================================
#  Entry-point
# ===================================================================
if __name__ == "__main__":
    app = CoMacro()
    app.mainloop()
