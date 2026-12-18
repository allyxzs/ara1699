
use crate::chart::chart_svg;use crate::json::{obj,Json};

pub fn summarize(items:Vec<Json>,extra:Vec<(&str,Json)>)->Json{
 let total=items.len() as f64;
 let avg=if total>0.0{(items.iter().map(|x|x.get("score").map(|v|v.f()).unwrap_or(0.0)).sum::<f64>()/total*10.0).round()/10.0}else{0.0};
 let top=items.iter().fold(None::<&Json>,|best,x|match best{None=>Some(x),Some(b) if x.get("score").map(|v|v.f()).unwrap_or(0.0)>b.get("score").map(|v|v.f()).unwrap_or(0.0)=>Some(x),Some(b)=>Some(b)})
   .map(|x|x.get("name").map(|v|v.s()).unwrap_or_default()).unwrap_or_default();
 let mut cats:std::collections::BTreeMap<String,f64>=Default::default();
 for x in &items{*cats.entry(x.get("category").map(|v|v.s()).unwrap_or_default()).or_default()+=1.0;}
 let mut pairs=vec![("total",Json::Num(total)),("average_score",Json::Num(avg)),("top",Json::Str(top)),
  ("categories",obj(cats.into_iter().map(|(k,v)|(Box::leak(k.into_boxed_str()) as &str,Json::Num(v))).collect())),
  ("items",Json::Arr(items))];
 pairs.extend(extra);obj(pairs)}

/// (number, name, function, language, port) — family 16xx catalog, ara1600–ara1698.
pub const CATALOG:&[(u32,&str,&str,&str,u32)]=&[
(1600,"Bancada · Física do Cotidiano","planeja experimentos seguros de física com coisas de casa","Go",16000),
(1601,"Periodic Table Explorer","interactive periodic table with element cards and trends","TypeScript",16010),
(1602,"Molecule Builder Lab","build simple molecules and count atoms, mass and bonds","Python",16020),
(1603,"pH Scale Notebook","pH scale explorer with household substances and indicators","Rust",16030),
(1604,"Chemical Reaction Balancer","balance simple chemical equations step by step","Go",16040),
(1605,"Acids and Bases Lab","acid-base titration simulator with honest simplifications","TypeScript",16050),
(1606,"Gas Laws Simulator","Boyle, Charles and ideal gas law simulator","Python",16060),
(1607,"Thermodynamics Notebook","heat, work and efficiency notebook with Carnot limit","Rust",16070),
(1608,"Electric Circuits Lab","series and parallel circuit calculator with Ohm's law","Go",16080),
(1609,"Magnetism Explorer","magnetic fields, poles and electromagnet explorer","TypeScript",16090),
(1610,"Optics Bench","lenses, mirrors and refraction bench simulator","Python",16100),
(1611,"Wave Interference Lab","wave superposition and interference pattern lab","Rust",16110),
(1612,"Sound and Acoustics Lab","frequency, wavelength and decibel calculator","Go",16120),
(1613,"Pendulum Physics Lab","pendulum period and energy laboratory","TypeScript",16130),
(1614,"Projectile Motion Lab","projectile trajectory simulator with drag notes","Python",16140),
(1615,"Friction and Inclines Lab","friction on inclined planes calculator","Rust",16150),
(1616,"Torque and Levers Lab","levers, torque and mechanical advantage lab","Go",16160),
(1617,"Fluid Pressure Lab","hydrostatic pressure and buoyancy calculator","TypeScript",16170),
(1618,"Heat Transfer Notebook","conduction, convection and radiation estimator","Python",16180),
(1619,"Energy Forms Converter","energy conversion and efficiency calculator","Rust",16190),
(1620,"Cell Biology Explorer","cell organelles explorer for animal and plant cells","Go",16200),
(1621,"DNA and Genetics Lab","DNA transcription, translation and Punnett squares","TypeScript",16210),
(1622,"Evolution Timeline","evolution milestones and natural selection explainer","Python",16220),
(1623,"Ecosystem Simulator","predator-prey and food web simulator","Rust",16230),
(1624,"Photosynthesis Lab","photosynthesis rate factors laboratory","Go",16240),
(1625,"Human Body Systems Atlas","human body systems atlas with function cards","TypeScript",16250),
(1626,"Brain and Senses Notebook","brain regions and senses notebook","Python",16260),
(1627,"Microbiology Notebook","bacteria, viruses and fungi notebook with culture notes","Rust",16270),
(1628,"Microscope Logbook","microscope session log with magnification calculator","Go",16280),
(1629,"Plant Growth Tracker","plant growth experiment tracker with light and water log","TypeScript",16290),
(1630,"Soil Science Notebook","soil types, pH and nutrient notebook for experiments","Python",16300),
(1631,"Water Quality Lab","water quality parameters notebook with safe ranges","Rust",16310),
(1632,"Weather Station Notebook","home weather station log with pressure trends","Go",16320),
(1633,"Climate Data Explorer","climate normals and anomaly explorer with demo data","TypeScript",16330),
(1634,"Geology Rock Identifier","rock and mineral identification guide by properties","Python",16340),
(1635,"Plate Tectonics Explorer","plate boundaries and continental drift explorer","Rust",16350),
(1636,"Volcano and Earthquake Lab","seismic waves and volcano types laboratory","Go",16360),
(1637,"Ocean Currents Explorer","ocean currents and tides explorer","TypeScript",16370),
(1638,"Fossil Record Atlas","fossils and geological eras atlas","Python",16380),
(1639,"Mineral Hardness Lab","Mohs hardness and mineral tests laboratory","Rust",16390),
(1640,"Astronomy-Chemistry Bridge","spectroscopy and elements in stars explainer","Go",16400),
(1641,"Lab Safety Notebook","laboratory safety checklist and hazard symbols notebook","TypeScript",16410),
(1642,"Scientific Method Planner","hypothesis, variables and experiment design planner","Python",16420),
(1643,"Measurement and Units Lab","SI units, prefixes and dimensional analysis lab","Rust",16430),
(1644,"Significant Figures Coach","significant figures and uncertainty coach","Go",16440),
(1645,"Statistics for Experiments","mean, spread and t-test intuition for experiments","TypeScript",16450),
(1646,"Graphing Lab Notebook","scatter plots, trend lines and residuals notebook","Python",16460),
(1647,"Data Logger Notebook","sensor data log with calibration notes, offline","Rust",16470),
(1648,"Arduino Experiment Planner","Arduino-style sensor experiment planner, no hardware needed","Go",16480),
(1649,"Robotics Kinematics Lab","robot arm joints and kinematics laboratory","TypeScript",16490),
(1650,"Materials Science Explorer","material properties comparison explorer","Python",16500),
(1651,"Polymers and Plastics Lab","polymer types and recycling codes laboratory","Rust",16510),
(1652,"Crystallography Notebook","crystal systems and lattice notebook","Go",16520),
(1653,"Nanotechnology Explorer","nanoscale size comparisons and applications explorer","TypeScript",16530),
(1654,"Biotechnology Notebook","fermentation, enzymes and biotech processes notebook","Python",16540),
(1655,"Enzyme Kinetics Lab","enzyme activity and Michaelis-Menten intuition lab","Rust",16550),
(1656,"Genetics Probability Lab","inheritance probability and pedigree laboratory","Go",16560),
(1657,"Epidemiology Simulator","SIR model epidemic simulator with honest limits","TypeScript",16570),
(1658,"Nutrition Science Notebook","macronutrients and label-reading science notebook","Python",16580),
(1659,"Sleep Science Tracker","sleep cycles and circadian rhythm tracker","Rust",16590),
(1660,"Exercise Physiology Lab","heart-rate zones and VO2 intuition laboratory","Go",16600),
(1661,"Pharmacology Basics Notebook","dose, half-life and clearance explainer, not medical advice","TypeScript",16610),
(1662,"Toxicology Dose Lab","dose-response and safety margins explainer","Python",16620),
(1663,"Forensic Science Notebook","forensic methods and evidence notebook, educational","Rust",16630),
(1664,"Archaeology Dating Lab","radiocarbon dating calculator and stratigraphy notes","Go",16640),
(1665,"Paleontology Field Notebook","dinosaur and fossil field notebook","TypeScript",16650),
(1666,"Botany Field Guide Builder","plant identification field guide builder","Python",16660),
(1667,"Zoology Classification Lab","animal classification and taxonomy laboratory","Rust",16670),
(1668,"Entomology Notebook","insect orders and identification notebook","Go",16680),
(1669,"Ornithology Field Log","bird observation log with behavior notes","TypeScript",16690),
(1670,"Marine Biology Explorer","ocean zones and marine life explorer","Python",16700),
(1671,"Freshwater Ecology Lab","pond and river ecology sampling laboratory","Rust",16710),
(1672,"Forest Ecology Notebook","forest layers, succession and carbon notebook","Go",16720),
(1673,"Pollinator Garden Lab","pollinators and flowering calendar laboratory","TypeScript",16730),
(1674,"Seed Bank Planner","seed saving, viability and germination planner","Python",16740),
(1675,"Compost Science Lab","compost ratios, temperature and decomposition lab","Rust",16750),
(1676,"Renewable Energy Lab","solar, wind and hydro output estimator","Go",16760),
(1677,"Battery Chemistry Lab","battery types, voltage and capacity laboratory","TypeScript",16770),
(1678,"Hydrogen and Fuels Notebook","fuels energy density and emissions notebook","Python",16780),
(1679,"Carbon Footprint Lab","household carbon footprint estimator with honest ranges","Rust",16790),
(1680,"Air Quality Notebook","AQI, particulates and indoor air notebook","Go",16800),
(1681,"Light and Color Lab","color mixing, spectra and perception laboratory","TypeScript",16810),
(1682,"Laser and Photonics Notebook","lasers, photons and fiber optics notebook","Python",16820),
(1683,"Quantum Concepts Explorer","quantum concepts explainer with honest analogies","Rust",16830),
(1684,"Relativity Notebook","special relativity time dilation notebook","Go",16840),
(1685,"Particle Physics Atlas","standard model particles atlas","TypeScript",16850),
(1686,"Nuclear Physics Notebook","radioactivity, half-life and shielding notebook","Python",16860),
(1687,"Fusion and Fission Lab","fusion and fission energy comparison laboratory","Rust",16870),
(1688,"Superconductivity Explorer","superconductors and cryogenics explorer","Go",16880),
(1689,"Semiconductor Lab","doping, diodes and transistors laboratory","TypeScript",16890),
(1690,"3D Printing Science Lab","3D printing materials and calibration laboratory","Python",16900),
(1691,"Science Fair Planner","science fair project planner with rubric checklist","Rust",16910),
(1692,"Citizen Science Lab","citizen science projects and data quality tracker","Go",16920),
(1693,"Science History Timeline","history of science discoveries timeline","TypeScript",16930),
(1694,"Women in Science Atlas","women scientists atlas across fields and eras","Python",16940),
(1695,"Brazilian Science Notebook","Brazilian research institutes and discoveries notebook","Rust",16950),
(1696,"Laboratory Notebook Keeper","dated lab notebook with observations and next steps","Go",16960),
(1697,"Experiment Replication Tracker","replication attempts and reproducibility tracker","TypeScript",16970),
(1698,"Science Glossary Trilingual","trilingual science glossary EN PT ES","Python",16980)];
pub fn catalog_items(query:&str,lang:&str)->Vec<Json>{
 let q=query.to_lowercase();
 CATALOG.iter().filter(|(n,name,func,language,_)|{
   (lang.is_empty()||language.eq_ignore_ascii_case(lang))&&
   (q.is_empty()||format!("ara{} {} {} {}",n,name,func,language).to_lowercase().contains(&q))})
  .map(|(n,name,func,language,port)|obj(vec![
   ("name",Json::Str(format!("ara{} · {}",n,name))),("category",Json::Str(language.to_string())),
   ("detail",Json::Str(func.to_string())),("number",Json::Num(*n as f64)),
   ("language",Json::Str(language.to_string())),("port",Json::Num(*port as f64)),
   ("url",Json::Str(format!("https://github.com/allyxzs/ara{}",n))),
   ("score",Json::Num(100.0))])).collect()}
pub fn analyze(input:&Json)->Result<Json,String>{
 let query=input.get("query").map(|v|v.s()).unwrap_or_default();
 let lang=input.get("lang").map(|v|v.s()).unwrap_or_default();
 if !lang.is_empty()&&!["Go","TypeScript","Python","Rust"].iter().any(|l|l.eq_ignore_ascii_case(&lang)){
  return Err("lang must be Go, TypeScript, Python, Rust or empty".into())}
 let items=catalog_items(&query,&lang);let found=items.len();
 Ok(summarize(items,vec![("catalog_total",Json::Num(99.0)),
  ("coverage_percent",Json::Num((found as f64/99.0*1000.0).round()/10.0)),
  ("query",Json::Str(query)),("lang_filter",Json::Str(lang))]))}
pub fn demo()->Json{analyze(&obj(vec![])).unwrap()}
pub fn chart()->String{let mut bars:Vec<(String,f64)>=vec![];
 for l in ["Go","TypeScript","Python","Rust"]{
  bars.push((l.to_string(),CATALOG.iter().filter(|x|x.3==l).count() as f64));}
 chart_svg("ARA 1699 · agents by language (1600-1698)",&bars,"#f472b6")}
