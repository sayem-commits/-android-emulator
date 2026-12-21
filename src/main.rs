use eframe::egui;
use std::{path::{Path, PathBuf}, process::{Command, Stdio}, sync::mpsc::{self, Receiver, Sender}, thread, time::Duration};

const AVD: &str = "SmoothDroid_Pixel6";
const IMAGE: &str = "system-images;android-35;google_apis;x86_64";

#[derive(Clone)]
enum Event { Log(String), Ready, Error(String), Booted, Installed(String) }
struct App {
    sdk: PathBuf,
    logs: Vec<String>,
    tx: Sender<Event>, rx: Receiver<Event>,
    busy: bool,
    booted: bool,
    apk: Option<PathBuf>,
    ram: u32,
    cores: u32,
    status: String,
}
impl Default for App {
    fn default() -> Self {
        let sdk = sdk_path(); let (tx,rx)=mpsc::channel();
        let mut app=Self { sdk, logs:vec![], tx,rx,busy:false,booted:false,apk:None,ram:4096,cores:4,status:String::new() };
        app.refresh_status(); app
    }
}
impl App {
    fn log(&mut self,s: impl Into<String>){ self.logs.push(s.into()); if self.logs.len()>500 { self.logs.drain(..100); } }
    fn exe(&self, part:&str)->PathBuf { self.sdk.join(part) }
    fn refresh_status(&mut self) {
        self.status=if self.exe("emulator/emulator.exe").exists() && self.exe("platform-tools/adb.exe").exists() { "Android Emulator installed".into() } else { "Setup required — Android SDK not detected".into() };
    }
    fn task(&mut self, label:&str, f: impl FnOnce(Sender<Event>)+Send+'static) {
        if self.busy {return} self.busy=true; self.log(label);
        let tx=self.tx.clone(); thread::spawn(move || f(tx));
    }
    fn setup(&mut self) {
        let sdk=self.sdk.clone(); self.task("Installing Android SDK components (several GB; one-time setup)...",move |tx| {
            let sdkman=sdk.join("cmdline-tools/latest/bin/sdkmanager.bat");
            if !sdkman.exists(){ let _=tx.send(Event::Error("Android command-line tools not found. Install Android Studio or download Google's command-line tools into the SDK directory shown in Settings.".into())); return; }
            let mut lic=sdk_tool(&sdkman); lic.arg(format!("--sdk_root={}",sdk.display())).arg("--licenses").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
            let _=lic.spawn().and_then(|mut child| { use std::io::Write; if let Some(mut input)=child.stdin.take(){let _=input.write_all(b"y\ny\ny\ny\ny\ny\ny\ny\ny\ny\n");} child.wait() });
            for pkg in ["platform-tools","emulator",IMAGE] {
                let _=tx.send(Event::Log(format!("Installing {pkg}…")));
                let mut tool=sdk_tool(&sdkman); let out=tool.arg(format!("--sdk_root={}",sdk.display())).arg(pkg).stdin(Stdio::null()).output();
                match out { Ok(o) if o.status.success()=>{}, Ok(o)=>{let _=tx.send(Event::Error(format!("SDK manager failed for {pkg}: {}",String::from_utf8_lossy(&o.stderr))));return},Err(e)=>{let _=tx.send(Event::Error(e.to_string()));return} }
            }
            let avdm=sdk.join("cmdline-tools/latest/bin/avdmanager.bat");
            let mut tool=sdk_tool(&avdm); let out=tool.args(["create","avd","-n",AVD,"-k",IMAGE,"-d","pixel_6","--force"]).stdin(Stdio::null()).output();
            if let Err(e)=out {let _=tx.send(Event::Error(format!("Could not create virtual device: {e}")));return;}
            tune_avd(); let _=tx.send(Event::Ready);
        });
    }
    fn launch(&mut self) {
        let sdk=self.sdk.clone(); let ram=self.ram; let cores=self.cores;
        self.task("Starting Android virtual device…",move |tx| {
            let exe=sdk.join("emulator/emulator.exe");
            let mut c=Command::new(exe); c.arg("-avd").arg(AVD).args(["-gpu","auto","-accel","on","-no-boot-anim","-no-snapshot-load","-cores"]).arg(cores.to_string()).arg("-memory").arg(ram.to_string()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            match c.spawn(){Ok(_)=>{let adb=sdk.join("platform-tools/adb.exe");for _ in 0..150 {thread::sleep(Duration::from_secs(2));if Command::new(&adb).args(["shell","getprop","sys.boot_completed"]).output().map(|o|o.stdout.starts_with(b"1")).unwrap_or(false){let _=tx.send(Event::Booted);return;}} let _=tx.send(Event::Error("Emulator launched but Android did not finish booting. Check virtualization support in Windows Features and BIOS.".into()));},Err(e)=>{let _=tx.send(Event::Error(format!("Launch failed: {e}. Ensure Windows Hypervisor Platform is enabled.")));}}
        });
    }
    fn install(&mut self) {
        let Some(apk)=self.apk.clone() else {return}; let adb=self.exe("platform-tools/adb.exe");
        self.task("Installing APK…",move |tx| match Command::new(adb).args(["install","-r","-t"]).arg(&apk).output(){Ok(o) if o.status.success()=>{let _=tx.send(Event::Installed(apk.file_name().unwrap_or_default().to_string_lossy().into()));},Ok(o)=>{let _=tx.send(Event::Error(String::from_utf8_lossy(&o.stderr).into()));},Err(e)=>{let _=tx.send(Event::Error(e.to_string()));}});
    }
}
impl eframe::App for App {
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        while let Ok(ev)=self.rx.try_recv(){match ev{Event::Log(s)=>self.log(s),Event::Ready=>{self.busy=false;self.log("Device created. You can launch it now.");self.refresh_status();},Event::Booted=>{self.busy=false;self.booted=true;self.log("Android is ready.");},Event::Installed(s)=>{self.busy=false;self.log(format!("Installed {s}"));},Event::Error(s)=>{self.busy=false;self.log(format!("ERROR: {s}"));}}}
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.heading("SmoothDroid"); ui.label("A simple Windows frontend for Google's Android Emulator"); ui.add_space(10.);
            ui.horizontal(|ui|{ui.label("Status:");ui.strong(&self.status);});
            ui.horizontal(|ui|{ui.label("SDK path:");ui.monospace(self.sdk.display().to_string());});
            ui.separator(); ui.heading("Device performance");
            ui.horizontal(|ui|{ui.label("Memory (MB)");ui.add(egui::Slider::new(&mut self.ram,2048..=8192).step_by(512.));ui.label("CPU cores");ui.add(egui::Slider::new(&mut self.cores,2..=8));});
            ui.small("GPU acceleration uses Google's emulator auto mode; hardware virtualization must be enabled in Windows and BIOS.");
            ui.add_space(10.);
            ui.horizontal(|ui|{
                if ui.add_enabled(!self.busy,egui::Button::new("1 · Set up Android")).clicked(){self.setup();}
                if ui.add_enabled(!self.busy && self.exe("emulator/emulator.exe").exists(),egui::Button::new("2 · Start emulator")).clicked(){self.launch();}
                if ui.add_enabled(!self.busy && self.booted,egui::Button::new("Install APK…")).clicked(){self.apk=rfd::FileDialog::new().add_filter("Android package","apk").pick_file();if self.apk.is_some(){self.install();}}
            });
            if self.busy {ui.spinner();ui.label("Working… check the log for progress.");}
            ui.separator();ui.heading("Activity"); egui::ScrollArea::vertical().stick_to_bottom(true).max_height(260.).show(ui,|ui|for l in &self.logs {ui.monospace(l);});
            ui.separator();ui.small("SmoothDroid is an interface to the official Android SDK and emulator. It does not include Android or Google's SDK; these are downloaded from Google by the Android SDK Manager.");
        });
        ctx.request_repaint_after(Duration::from_millis(150));
    }
}
fn sdk_tool(path:&Path)->Command {
    #[cfg(windows)] { let mut c=Command::new("cmd.exe"); c.arg("/D").arg("/C").arg(path); c }
    #[cfg(not(windows))] { Command::new(path) }
}
fn sdk_path()->PathBuf{
    if let Ok(p)=std::env::var("ANDROID_SDK_ROOT"){return p.into()} if let Ok(p)=std::env::var("ANDROID_HOME"){return p.into()}
    if cfg!(windows){if let Ok(p)=std::env::var("LOCALAPPDATA"){return Path::new(&p).join("Android/Sdk");}}
    PathBuf::from("sdk")
}
fn tune_avd(){
    let home=std::env::var("ANDROID_AVD_HOME").map(PathBuf::from).or_else(|_|std::env::var("USERPROFILE").map(|p|PathBuf::from(p).join(".android/avd"))).unwrap_or_default();
    let cfg=home.join(format!("{AVD}.avd/config.ini"));if let Ok(mut s)=std::fs::read_to_string(&cfg){for (k,v) in [("hw.ramSize","4096"),("hw.cpu.ncore","4"),("hw.gpu.enabled","yes"),("hw.gpu.mode","auto")]{let prefix=format!("{k}=");if let Some(line)=s.lines().find(|x|x.starts_with(&prefix)){s=s.replace(line,&format!("{k}={v}"));}else{s.push_str(&format!("\n{k}={v}"));}}let _=std::fs::write(cfg,s);}
}
fn main()->eframe::Result{
    let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([820.,680.]).with_min_inner_size([680.,520.]).with_title("SmoothDroid"),..Default::default()};
    eframe::run_native("SmoothDroid",opts,Box::new(|_|Ok(Box::<App>::default())))
}
