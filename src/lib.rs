use colored::Colorize;

pub struct LogoBuilder {
    pub title: String,
    pub links: Vec<(String, Option<String>)>,
    pub stats: Vec<(String, Option<usize>)>,
}

impl LogoBuilder {
    pub fn new() -> Self {
        let mut logo = Self {
            title: "           )          )         (     (     (        )         (           \n       ( /(       ( /(         )\\ )  )\\ )  )\\ )  ( /(   (     )\\ )        \n    )  )\\())    ) )\\())    (  (()/( (()/( (()/(  )\\())  )\\   (()/(   (    \n ( /( ((_)\\  ( /(((_)\\     )\\  /(_)) /(_)) /(_))((_)\\((((_)(  /(_))  )\\   \n )\\())__((_) )\\())_((_) _ ((_)(_))  (_))  (_))   _((_))\\ _ )\\(_))_  ((_)  \n((_)\\ \\ \\/ /((_)\\| \\|| || | | || |   | |   / __| | || |(_)_\\(_)|   \\ | __| \n\\ \\ /  >  < \\ \\ /| .` || |_| || |__ | |__ \\__ \\ | __ | / _ \\  | |) || _|  \n/_\\_\\ /_/\\_\\/_\\_\\|_|\\_| \\___/ |____||____||___/ |_||_|/_/ \\_\\ |___/ |___| \n                                                                          \n═══════════════════════════════════════════════════════════════════════════".to_string(),
            links: Vec::new(),
            stats: Vec::new(),
        };
        
        // Add your custom links
        logo.add_link("�� C_O_M_B_O_S [l̸i̸v̸e̸]̸", Some("https://t.me/+jDKb8DmGYbFkYTQ1"));
        logo.add_link("🛠️ T_O_O_L_S [s̸e̸c̸u̸r̸e̸]̸", Some("https://t.me/+jY0A36dJQRYzMzI1"));
        logo.add_link("🌍 P_R_O_X_I_E_S [h̸o̸u̸r̸l̸y̸]̸", Some("https://t.me/+3elhtCx6PM0xMWNl"));
        logo.add_link("💬 C_H_A_T - G_R_O_U_P [o̸p̸e̸n̸]̸", Some("https://t.me/+DJqE26Q_WrZmOGQ1"));
        logo.add_link("📧 CONTACT: @NULLSHADExXx", Some("https://discord.gg/WYnTDJqG"));
        
        logo
    }

    pub fn add_link(&mut self, text: &str, url: Option<&str>) {
        self.links.push((text.to_string(), url.map(|s| s.to_string())));
    }

    pub fn add_stat(&mut self, text: &str, value: Option<usize>) {
        self.stats.push((text.to_string(), value));
    }

    pub fn entry_extra(&mut self, text: &str, value: Option<usize>) {
        self.add_stat(text, value);
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        output.push_str(&self.title);
        output.push('\n');
        
        for (text, _url) in &self.links {
            output.push_str(&format!("  {}\n", text));
        }
        
        output.push_str("═══════════════════════════════════════════════════════════════════════════\n");
        
        for (text, value) in &self.stats {
            if let Some(val) = value {
                output.push_str(&format!("  {}: {}\n", text, val));
            } else {
                output.push_str(&format!("  {}\n", text));
            }
        }
        
        output.push_str("═══════════════════════════════════════════════════════════════════════════");
        output
    }
}
