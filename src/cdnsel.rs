use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};

use lazy_static::lazy_static;
use ureq::config::Config;

use crate::{
    pkgquery::PkgQuery,
    utils::{END, GREEN, Logs},
};

#[derive(Debug)]
pub struct CDN<'a> {
    pub url: &'a str,
    pub time: u64,
}

#[derive(Debug)]
pub struct CDNSel {
    pub cdns: Vec<&'static str>,
    pub ok_cdns: Vec<CDN<'static>>,
    pub fastest_one: String,
}

lazy_static! {
    static ref CDN_LIST: Vec<&'static str> = vec![
        // Fastly (CDN)
        "https://cdn.openbsd.org/pub/OpenBSD/",
        // Cloudflare (CDN)
        "https://cloudflare.cdn.openbsd.org/pub/OpenBSD/",
        // LeaseWeb (CDN)
        "https://mirror.leaseweb.com/pub/OpenBSD/",
        // PlanetUnix (CDN)
        "https://mirror.planetunix.net/pub/OpenBSD/",
        // AS250.net (CDN)
        "https://openbsd.as250.net/pub/OpenBSD/",

        // Australia (Canberra)
        "https://mirror.aarnet.edu.au/pub/OpenBSD/",
        // Austria (Vienna)
        "https://ftp2.eu.openbsd.org/pub/OpenBSD/",
        // Brazil (Curitiba)
        "https://openbsd.c3sl.ufpr.br/pub/OpenBSD/",
        // Bulgaria (Sofia)
        "https://openbsd.ipacct.com/pub/OpenBSD/",
        // Bulgaria (Sofia)
        "https://mirror.telepoint.bg/pub/OpenBSD/",
        // Canada (Alberta)
        "https://ftp.OpenBSD.org/pub/OpenBSD/",
        // Canada (Toronto, ON)
        "https://openbsd.cs.toronto.edu/pub/OpenBSD/",
        // China
        "https://mirrors.aliyun.com/pub/OpenBSD/",
        // Costa Rica
        "https://mirrors.ucr.ac.cr/pub/OpenBSD/",
        // Denmark (Aalborg)
        "https://mirrors.dotsrc.org/pub/OpenBSD/",
        // Denmark (Copenhagen)
        "https://mirror.group.one/pub/OpenBSD/",
        // France (Paris)
        "https://ftp.fr.openbsd.org/pub/OpenBSD/",
        // France (Paris)
        "https://ftp.lip6.fr/pub/OpenBSD/",
        // France (Paris)
        "https://mirrors.ircam.fr/pub/OpenBSD/",
        // France (Lyon)
        "https://mirror.ibcp.fr/pub/OpenBSD/",
        // Germany (Berlin)
        "https://ftp.spline.de/pub/OpenBSD/",
        // Germany (Esslingen)
        "https://mirror.hs-esslingen.de/pub/OpenBSD/",
        //Germany (Aachen)
        "https://ftp.halifax.rwth-aachen.de/pub/OpenBSD/",
        // Germany (Hamburg)
        "https://artfiles.org/openbsd/",
        // Germany (Frankfurt)
        "https://ftp.hostserver.de/pub/OpenBSD/",
        // Germany (Erlangen)
        "https://ftp.fau.de/pub/OpenBSD/",
        // Greece (Heraklion)
        "https://ftp.cc.uoc.gr/pub/OpenBSD/",
        // Japan (Nomi, Ishikawa)
        "https://ftp.jaist.ac.jp/pub/OpenBSD/",
        // Japan (Wako-City, Saitama)
        "https://ftp.riken.jp/pub/OpenBSD/",
        // Japan (Tokyo)
        "https://repo.jing.rocks/pub/OpenBSD/",
        // Lithuania (Kaunas)
        "https://mirror.litnet.lt/pub/OpenBSD/",
        // Moldova (Chisinau)
        "https://mirror.ihost.md/pub/OpenBSD/",
        // The Netherlands (Utrecht)
        "https://ftp.nluug.nl/pub/OpenBSD/",
        // The Netherlands (Ede)
        "https://ftp.bit.nl/pub/OpenBSD/",
        // The Netherlands (Amsterdam)
        "https://mirror.laylo.nl/pub/OpenBSD/",
        // The Netherlands (Amsterdam)
        "https://mirror.businessconnect.nl/pub/OpenBSD/",
        // New Zealand (Anycast within NZ)
        "https://mirror.fsmg.org.nz/pub/OpenBSD/",
        // Norway (Oslo)
        "https://ftp.eu.openbsd.org/pub/OpenBSD/",
        // Poland (Warsaw)
        "https://ftp.icm.edu.pl/pub/OpenBSD/",
        // Poland (Poznan)
        "https://ftp.psnc.pl/pub/OpenBSD/",
        // Portugal (Lisbon)
        "https://ftp.rnl.tecnico.ulisboa.pt/pub/OpenBSD/",
        // Romania (Bucharest)
        "https://mirrors.chroot.ro/pub/OpenBSD/",
        // Romania (Bucharest)
        "https://mirrors.pidginhost.com/pub/OpenBSD/",
        // Russia (Moscow)
        "https://mirror.yandex.ru/pub/OpenBSD/",
        // Singapore
        "https://mirror.freedif.org/pub/OpenBSD/",
        // Spain (Madrid)
        "https://mirror.raiolanetworks.com/pub/OpenBSD/",
        // Sweden (Linkping)
        "https://ftp.lysator.liu.se/pub/OpenBSD/",
        // Switzerland (Linthal, GL)
        "https://mirror.ungleich.ch/pub/OpenBSD/",
        // Ukraine (Odesa)
        "https://openbsd.paket.ua/pub/OpenBSD/",
        // Ukraine
        "https://openbsd.eu.paket.ua/pub/OpenBSD/",
        // United Kingdom (Kent)
        "https://www.mirrorservice.org/pub/OpenBSD/",
        // United Kingdom (Oxford)
        "https://mirror.ox.ac.uk/pub/OpenBSD/",
        // USA (San Francisco, CA)
        "https://mirrors.sonic.net/pub/OpenBSD/",
        // USA (Berkeley, CA)
        "https://mirrors.ocf.berkeley.edu/pub/OpenBSD/",
        // USA (Arlington Heights, IL)
        "https://mirrors.gigenet.com/pub/OpenBSD/",
        // USA (West Lafayette, IN)
        "https://plug-mirror.rcac.purdue.edu/pub/OpenBSD/",
        // USA (Cambridge, MA)
        "https://mirrors.mit.edu/pub/OpenBSD/",
        // USA (Piscataway, NJ)
        "https://openbsd.mirror.constant.com/pub/OpenBSD/",
        // USA (New York, NY)
        "https://ftp.usa.openbsd.org/pub/OpenBSD/",
        // USA (Pittsburgh, PA)
        "https://openbsd.mirrors.hoobly.com/pub/OpenBSD/",

        // Germany (Falkenstein)
        "http://mirror.junda.nl/pub/OpenBSD/",
        // Norway (Oslo)
        "http://ftp.uio.no/pub/OpenBSD/",
        // Philippines (Cebu)
        "http://mirror.rise.ph/pub/OpenBSD/",
        // USA (Boise, ID)
        "http://mirrors.syringanetworks.net/pub/OpenBSD/"
    ];
}

impl CDNSel {
    pub fn apply_cdn_list() -> Self {
        Self {
            cdns: CDN_LIST.clone(),
            ok_cdns: vec![],
            fastest_one: "".to_string(),
        }
    }

    pub fn select_fast(&mut self) {
        let config = Config::builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .build();
        let agent = ureq::Agent::new_with_config(config);

        println!("{GREEN}*{END} selecting cdn...");
        for cdn in &self.cdns {
            let prev = Instant::now();
            match agent.get(*cdn).call() {
                Ok(_) => {
                    let now = Instant::now();
                    let diff = now - prev;
                    self.ok_cdns.push(CDN {
                        url: cdn,
                        // u64::MAX is 18446744073709551615 which is enough to hold
                        // all digits and still not even come close to overflow it.
                        time: diff.as_millis() as u64,
                    });
                    println!("{GREEN}*{END} took: {}ms ({})", diff.as_millis(), cdn);
                }

                Err(e) => Logs::Err(&e.to_string()).show(),
            }
        }

        self.fastest_one = self
            .ok_cdns
            .iter()
            .min_by(|x, y| x.time.cmp(&y.time))
            .unwrap()
            .url
            .to_string();
    }

    fn write_fastest_cdn(&self, path: impl AsRef<Path>) -> Result<&str, io::Error> {
        let mut file = File::options().append(true).open(path)?;

        writeln!(&mut file, "OPENBSD_CDN={}", &self.fastest_one)?;
        Ok(&self.fastest_one)
    }

    fn remove_old_cdn<P: AsRef<Path>>(&self, orig_path: P, tmp_path: P) -> Result<(), io::Error> {
        let data = fs::read_to_string(&orig_path)?;

        if let Ok(_) = fs::remove_file(&tmp_path) {};
        if data.contains("OPENBSD_CDN=") {
            let mut file = File::options()
                .write(true)
                .create_new(true)
                .append(true)
                .open(&tmp_path)?;
            for line in data.lines() {
                if !line.contains("OPENBSD_CDN=") {
                    writeln!(file, "{}", line)?;
                }
            }

            fs::remove_file(&orig_path)?;
            fs::rename(&tmp_path, &orig_path)?;
        }

        Ok(())
    }

    pub fn apply_cdn_config(
        &mut self,
        pkgq: &PkgQuery,
        overwrite: bool,
    ) -> Result<String, io::Error> {
        let orig_path = format!("{}/pkgquery.conf", pkgq.get_config_path().unwrap());
        let data = fs::read_to_string(&orig_path)?;
        let have_cdn = data.contains("OPENBSD_CDN=");

        if !have_cdn {
            self.select_fast();
            Ok(self.write_fastest_cdn(&orig_path)?.into())
        } else {
            if overwrite {
                self.select_fast();
                let tmp_path = format!("{}.tmp", orig_path);
                self.remove_old_cdn(&orig_path, &tmp_path)?;
                Ok(self.write_fastest_cdn(&orig_path)?.into())
            } else {
                Ok("".into())
            }
        }
    }
}
