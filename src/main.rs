use eframe::egui;
use std::{path::PathBuf, process::{Command, Stdio}, sync::mpsc::{self, Receiver, Sender}, thread, time::Duration};

#[derive(Clone)]
enum Event { Log(String), Error(String), Launched }
struct App {
    qemu: Option<PathBuf>, image: Option<PathBuf>, adb: Option<PathBuf>,
    logs: Vec<String>, tx: Sender<Event>, rx: Receiver<Event>, busy: bool,
    ram: u32, cores: u32, adb_connected: bool,
}
impl Default for App {
    fn default() -> Self {
        let (tx,rx)=mpsc::channel();
        Self { qemu:find_on_path("qemu-system-x86_64.exe"), image:None, adb:find_on_path("adb.exe"), logs:vec![], tx,rx,busy:false,ram:4096,cores:4,adb_connected:false }
    }
}
impl App {
    fn log(&mut self,s: impl Into<String>){ self.logs.push(s.into()); if self.logs.len()>500 {self.logs.drain(..100);} }
    fn task(&mut self,label:&str,f:impl FnOnce(Sender<Event>)+Send+'static){if self.busy{return}self.busy=true;self.log(label);let tx=self.tx.clone();thread::spawn(move||f(tx));}
    fn launch(&mut self){
        let Some(qemu)=self.qemu.clone() else {self.log("Select qemu-system-x86_64.exe first.");return};
        let Some(image)=self.image.clone() else {self.log("Select an Android-x86 compatible ISO or disk image first.");return};
        let (ram,cores)=(self.ram,self.cores);
        self.task("Launching QEMU virtual machine…",move|tx|{
            let ext=image.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
            let mut cmd=Command::new(qemu);
            cmd.args(["-machine","q35,accel=whpx:tcg","-cpu","max","-m"]).arg(ram.to_string()).args(["-smp"]).arg(cores.to_string()).args(["-vga","std","-netdev","user,id=net0,hostfwd=tcp::5555-:5555","-device","e1000,netdev=net0"]);
            if ext=="iso" {cmd.arg("-cdrom").arg(image).args(["-boot","d"]);} else {let fmt=if ext=="qcow2"{"qcow2"}else{"raw"};cmd.arg("-drive").arg(format!("file={},format={fmt},if=virtio",image.display()));}
            match cmd.stdin(Stdio::null()).spawn(){Ok(_)=>{let _=tx.send(Event::Log("QEMU started. Install/boot the selected Android-x86 image in its window. APK install needs ADB enabled in the guest and an ADB executable selected below.".into()));let _=tx.send(Event::Launched);},Err(e)=>{let _=tx.send(Event::Error(format!("Could not start QEMU: {e}. Ensure your QEMU build supports WHPX; try a current 64-bit Windows QEMU build.")));}}
        });
    }
    fn connect_adb(&mut self){
        let Some(adb)=self.adb.clone() else {self.log("Select adb.exe first.");return};
        self.task("Connecting ADB to Android guest on localhost:5555…",move|tx|match Command::new(adb).args(["connect","127.0.0.1:5555"]).output(){Ok(o) if o.status.success()=>{let _=tx.send(Event::Log(String::from_utf8_lossy(&o.stdout).trim().to_string()));let _=tx.send(Event::Launched);},Ok(o)=>{let _=tx.send(Event::Error(String::from_utf8_lossy(&o.stderr).into()));},Err(e)=>{let _=tx.send(Event::Error(e.to_string()));}});
    }
    fn install_apk(&mut self,apk:PathBuf){
        let Some(adb)=self.adb.clone() else {self.log("Select adb.exe first.");return};
        self.task("Installing APK via ADB…",move|tx|match Command::new(adb).args(["-s","127.0.0.1:5555","install","-r","-t"]).arg(&apk).output(){Ok(o) if o.status.success()=>{let _=tx.send(Event::Log(format!("APK installed: {}",apk.file_name().unwrap_or_default().to_string_lossy())));let _=tx.send(Event::Launched);},Ok(o)=>{let _=tx.send(Event::Error(format!("ADB install failed: {}",String::from_utf8_lossy(&o.stderr))));},Err(e)=>{let _=tx.send(Event::Error(e.to_string()));}});
    }
}
impl eframe::App for App {
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  while let Ok(e)=self.rx.try_recv(){match e{Event::Log(s)=>self.log(s),Event::Launched=>{self.busy=false;},Event::Error(s)=>{self.busy=false;self.log(format!("ERROR: {s}"));}}}
  egui::CentralPanel::default().show(ctx,|ui|{
   ui.heading("SmoothDroid");ui.label("Run a clean Android-x86-compatible image with QEMU");ui.add_space(8.);
   ui.label("No Google Android Emulator or Google system image is included. You provide the QEMU program and a legally obtained Android-x86-compatible image.");ui.separator();
   ui.horizontal(|ui|{ui.label("QEMU:");ui.label(self.qemu.as_ref().map(|p|p.display().to_string()).unwrap_or("Not selected".into()));if ui.button("Choose QEMU…").clicked(){self.qemu=rfd::FileDialog::new().add_filter("QEMU executable",&["exe"]).pick_file();}});
   ui.horizontal(|ui|{ui.label("Android image:");ui.label(self.image.as_ref().map(|p|p.display().to_string()).unwrap_or("Not selected".into()));if ui.button("Choose image…").clicked(){self.image=rfd::FileDialog::new().add_filter("ISO or disk image",&["iso","qcow2","img","raw"]).pick_file();}});
   ui.horizontal(|ui|{ui.label("ADB (optional):");ui.label(self.adb.as_ref().map(|p|p.display().to_string()).unwrap_or("Not selected".into()));if ui.button("Choose ADB…").clicked(){self.adb=rfd::FileDialog::new().add_filter("ADB executable",&["exe"]).pick_file();}});
   ui.separator();ui.heading("Performance");ui.horizontal(|ui|{ui.label("RAM (MB)");ui.add(egui::Slider::new(&mut self.ram,2048..=8192).step_by(512.));ui.label("CPU cores");ui.add(egui::Slider::new(&mut self.cores,2..=8));});
   ui.small("QEMU tries WHPX hardware acceleration, with TCG as fallback. Actual speed depends on the guest image, host virtualization, and graphics drivers.");ui.add_space(8.);
   ui.horizontal(|ui|{if ui.add_enabled(!self.busy,egui::Button::new("Start Android in QEMU")).clicked(){self.launch();}if ui.add_enabled(!self.busy && self.adb.is_some(),egui::Button::new("Connect ADB")).clicked(){self.connect_adb();}if ui.add_enabled(!self.busy && self.adb.is_some(),egui::Button::new("Install APK…")).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Android package",&["apk"]).pick_file(){self.install_apk(p);}}});
   if self.busy{ui.spinner();ui.label("Working…");}
   ui.separator();ui.heading("Activity");egui::ScrollArea::vertical().stick_to_bottom(true).max_height(180.).show(ui,|ui|for l in &self.logs{ui.monospace(l);});
   ui.separator();ui.small("Clean Android/AOSP-compatible images omit Google apps and Play services by design. Some APKs that depend on Google Play Services will not work. SmoothDroid does not bundle QEMU or Android images.");
  });ctx.request_repaint_after(Duration::from_millis(150));
 }
}
fn find_on_path(name:&str)->Option<PathBuf>{std::env::var_os("PATH").and_then(|p|std::env::split_paths(&p).map(|d|d.join(name)).find(|p|p.is_file()))}
fn main()->eframe::Result{let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([850.,690.]).with_min_inner_size([680.,540.]).with_title("SmoothDroid"),..Default::default()};eframe::run_native("SmoothDroid",opts,Box::new(|_|Ok(Box::<App>::default())))}
