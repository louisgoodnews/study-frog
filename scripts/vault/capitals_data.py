"""World capitals for the debugging vault (TASK-0383): 193 UN members plus the Vatican, by continent.

Each entry is (country, capital, aliases). Aliases are other names of the country; the generator turns
each into an extra link target ("Capital of <alias>"). Transcontinental states sit where the UN
geoscheme puts them, except Cyprus, Russia and Turkey (Europe, Europe, Asia), which follow common use.
"""

AFRICA = [
    ("Algeria", "Algiers", []), ("Angola", "Luanda", []), ("Benin", "Porto-Novo", []),
    ("Botswana", "Gaborone", []), ("Burkina Faso", "Ouagadougou", []), ("Burundi", "Gitega", []),
    ("Cabo Verde", "Praia", ["Cape Verde"]), ("Cameroon", "Yaoundé", []),
    ("Central African Republic", "Bangui", []), ("Chad", "N'Djamena", []), ("Comoros", "Moroni", []),
    ("Democratic Republic of the Congo", "Kinshasa", ["DR Congo"]),
    ("Republic of the Congo", "Brazzaville", ["Congo-Brazzaville"]),
    ("Côte d'Ivoire", "Yamoussoukro", ["Ivory Coast"]), ("Djibouti", "Djibouti", []),
    ("Egypt", "Cairo", []), ("Equatorial Guinea", "Malabo", []), ("Eritrea", "Asmara", []),
    ("Eswatini", "Mbabane", ["Swaziland"]), ("Ethiopia", "Addis Ababa", []), ("Gabon", "Libreville", []),
    ("The Gambia", "Banjul", ["Gambia"]), ("Ghana", "Accra", []), ("Guinea", "Conakry", []),
    ("Guinea-Bissau", "Bissau", []), ("Kenya", "Nairobi", []), ("Lesotho", "Maseru", []),
    ("Liberia", "Monrovia", []), ("Libya", "Tripoli", []), ("Madagascar", "Antananarivo", []),
    ("Malawi", "Lilongwe", []), ("Mali", "Bamako", []), ("Mauritania", "Nouakchott", []),
    ("Mauritius", "Port Louis", []), ("Morocco", "Rabat", []), ("Mozambique", "Maputo", []),
    ("Namibia", "Windhoek", []), ("Niger", "Niamey", []), ("Nigeria", "Abuja", []),
    ("Rwanda", "Kigali", []), ("São Tomé and Príncipe", "São Tomé", []), ("Senegal", "Dakar", []),
    ("Seychelles", "Victoria", []), ("Sierra Leone", "Freetown", []), ("Somalia", "Mogadishu", []),
    ("South Africa", "Pretoria", []), ("South Sudan", "Juba", []), ("Sudan", "Khartoum", []),
    ("Tanzania", "Dodoma", []), ("Togo", "Lomé", []), ("Tunisia", "Tunis", []),
    ("Uganda", "Kampala", []), ("Zambia", "Lusaka", []), ("Zimbabwe", "Harare", []),
]

ASIA = [
    ("Afghanistan", "Kabul", []), ("Armenia", "Yerevan", []), ("Azerbaijan", "Baku", []),
    ("Bahrain", "Manama", []), ("Bangladesh", "Dhaka", []), ("Bhutan", "Thimphu", []),
    ("Brunei", "Bandar Seri Begawan", []), ("Cambodia", "Phnom Penh", []), ("China", "Beijing", []),
    ("Georgia", "Tbilisi", []), ("India", "New Delhi", []), ("Indonesia", "Jakarta", []),
    ("Iran", "Tehran", []), ("Iraq", "Baghdad", []),
    ("Israel", "Jerusalem (proclaimed; most embassies are in Tel Aviv)", []),
    ("Japan", "Tokyo", []), ("Jordan", "Amman", []), ("Kazakhstan", "Astana", []),
    ("Kuwait", "Kuwait City", []), ("Kyrgyzstan", "Bishkek", []), ("Laos", "Vientiane", []),
    ("Lebanon", "Beirut", []), ("Malaysia", "Kuala Lumpur", []), ("Maldives", "Malé", []),
    ("Mongolia", "Ulaanbaatar", []), ("Myanmar", "Naypyidaw", ["Burma"]), ("Nepal", "Kathmandu", []),
    ("North Korea", "Pyongyang", []), ("Oman", "Muscat", []), ("Pakistan", "Islamabad", []),
    ("Philippines", "Manila", []), ("Qatar", "Doha", []), ("Saudi Arabia", "Riyadh", []),
    ("Singapore", "Singapore", []), ("South Korea", "Seoul", []),
    ("Sri Lanka", "Sri Jayawardenepura Kotte", []), ("Syria", "Damascus", []),
    ("Tajikistan", "Dushanbe", []), ("Thailand", "Bangkok", []), ("Timor-Leste", "Dili", ["East Timor"]),
    ("Türkiye", "Ankara", ["Turkey"]), ("Turkmenistan", "Ashgabat", []),
    ("United Arab Emirates", "Abu Dhabi", ["UAE"]), ("Uzbekistan", "Tashkent", []),
    ("Vietnam", "Hanoi", []), ("Yemen", "Sana'a", []),
]

EUROPE = [
    ("Albania", "Tirana", []), ("Andorra", "Andorra la Vella", []), ("Austria", "Vienna", []),
    ("Belarus", "Minsk", []), ("Belgium", "Brussels", []), ("Bosnia and Herzegovina", "Sarajevo", []),
    ("Bulgaria", "Sofia", []), ("Croatia", "Zagreb", []), ("Cyprus", "Nicosia", []),
    ("Czechia", "Prague", ["Czech Republic"]), ("Denmark", "Copenhagen", []), ("Estonia", "Tallinn", []),
    ("Finland", "Helsinki", []), ("France", "Paris", []), ("Germany", "Berlin", []),
    ("Greece", "Athens", []), ("Hungary", "Budapest", []), ("Iceland", "Reykjavík", []),
    ("Ireland", "Dublin", []), ("Italy", "Rome", []), ("Latvia", "Riga", []),
    ("Liechtenstein", "Vaduz", []), ("Lithuania", "Vilnius", []), ("Luxembourg", "Luxembourg", []),
    ("Malta", "Valletta", []), ("Moldova", "Chișinău", []), ("Monaco", "Monaco", []),
    ("Montenegro", "Podgorica", []), ("Netherlands", "Amsterdam", []),
    ("North Macedonia", "Skopje", ["Macedonia"]), ("Norway", "Oslo", []), ("Poland", "Warsaw", []),
    ("Portugal", "Lisbon", []), ("Romania", "Bucharest", []), ("Russia", "Moscow", []),
    ("San Marino", "San Marino", []), ("Serbia", "Belgrade", []), ("Slovakia", "Bratislava", []),
    ("Slovenia", "Ljubljana", []), ("Spain", "Madrid", []), ("Sweden", "Stockholm", []),
    ("Switzerland", "Bern", []), ("Ukraine", "Kyiv", []), ("United Kingdom", "London", ["UK"]),
    ("Vatican City", "Vatican City", ["Holy See"]),
]

NORTH_AMERICA = [
    ("Antigua and Barbuda", "Saint John's", []), ("The Bahamas", "Nassau", ["Bahamas"]),
    ("Barbados", "Bridgetown", []), ("Belize", "Belmopan", []), ("Canada", "Ottawa", []),
    ("Costa Rica", "San José", []), ("Cuba", "Havana", []), ("Dominica", "Roseau", []),
    ("Dominican Republic", "Santo Domingo", []), ("El Salvador", "San Salvador", []),
    ("Grenada", "Saint George's", []), ("Guatemala", "Guatemala City", []),
    ("Haiti", "Port-au-Prince", []), ("Honduras", "Tegucigalpa", []), ("Jamaica", "Kingston", []),
    ("Mexico", "Mexico City", []), ("Nicaragua", "Managua", []), ("Panama", "Panama City", []),
    ("Saint Kitts and Nevis", "Basseterre", []), ("Saint Lucia", "Castries", []),
    ("Saint Vincent and the Grenadines", "Kingstown", []),
    ("Trinidad and Tobago", "Port of Spain", []), ("United States", "Washington, D.C.", ["USA"]),
]

SOUTH_AMERICA = [
    ("Argentina", "Buenos Aires", []), ("Bolivia", "Sucre", []), ("Brazil", "Brasília", []),
    ("Chile", "Santiago", []), ("Colombia", "Bogotá", []), ("Ecuador", "Quito", []),
    ("Guyana", "Georgetown", []), ("Paraguay", "Asunción", []), ("Peru", "Lima", []),
    ("Suriname", "Paramaribo", []), ("Uruguay", "Montevideo", []), ("Venezuela", "Caracas", []),
]

OCEANIA = [
    ("Australia", "Canberra", []), ("Fiji", "Suva", []), ("Kiribati", "South Tarawa", []),
    ("Marshall Islands", "Majuro", []), ("Micronesia", "Palikir", []),
    ("Nauru", "Yaren (no official capital)", []), ("New Zealand", "Wellington", []),
    ("Palau", "Ngerulmud", []), ("Papua New Guinea", "Port Moresby", []), ("Samoa", "Apia", []),
    ("Solomon Islands", "Honiara", []), ("Tonga", "Nuku'alofa", []), ("Tuvalu", "Funafuti", []),
    ("Vanuatu", "Port Vila", []),
]

CONTINENTS = [
    ("Africa", AFRICA), ("Asia", ASIA), ("Europe", EUROPE),
    ("North America", NORTH_AMERICA), ("South America", SOUTH_AMERICA), ("Oceania", OCEANIA),
]

# (country, prompt, reference answer, accepted alternatives, rubric) for the "Tricky capitals" stack.
TRICKY = [
    ("Bolivia", "Bolivia has two capitals. Name both and say what each one is.",
     "Sucre is the constitutional capital; La Paz is the seat of government.",
     ["Sucre and La Paz", "La Paz and Sucre"], ["Sucre", "La Paz"]),
    ("South Africa", "South Africa splits its capital functions across three cities. Name them.",
     "Pretoria (executive), Cape Town (legislative) and Bloemfontein (judicial).",
     ["Pretoria, Cape Town and Bloemfontein"], ["Pretoria", "Cape Town", "Bloemfontein"]),
    ("Netherlands", "What is the capital of the Netherlands, and where does the government sit?",
     "Amsterdam is the capital; the government and parliament sit in The Hague.",
     ["Amsterdam"], ["Amsterdam", "The Hague"]),
    ("Côte d'Ivoire", "Which city is the official capital of Côte d'Ivoire, and which is its largest city?",
     "Yamoussoukro is the official capital; Abidjan is the largest city and economic centre.",
     ["Yamoussoukro"], ["Yamoussoukro", "Abidjan"]),
    ("Malaysia", "Kuala Lumpur is the capital of Malaysia. Where is the federal administrative centre?",
     "Putrajaya.", ["Putrajaya"], []),
    ("Sri Lanka", "What is the legislative capital of Sri Lanka, and what is the commercial capital?",
     "Sri Jayawardenepura Kotte is the legislative capital; Colombo is the commercial capital.",
     ["Kotte and Colombo"], ["Sri Jayawardenepura Kotte", "Colombo"]),
    ("Benin", "Porto-Novo is Benin's official capital. Which city is the seat of government?",
     "Cotonou.", ["Cotonou"], []),
    ("Eswatini", "Eswatini has an administrative and a royal and legislative capital. Name both.",
     "Mbabane (administrative) and Lobamba (royal and legislative).",
     ["Mbabane and Lobamba", "Lobamba and Mbabane"], ["Mbabane", "Lobamba"]),
    ("Tanzania", "Dodoma is Tanzania's official capital. Which city was the capital before it?",
     "Dar es Salaam.", ["Dar es Salaam"], []),
    ("Burundi", "Gitega became Burundi's political capital in 2019. Which city was the capital before?",
     "Bujumbura, which remains the economic capital.", ["Bujumbura"], []),
    ("Kazakhstan", "What was Astana called between 2019 and 2022?",
     "Nur-Sultan.", ["Nur-Sultan", "Nursultan"], []),
    ("Nauru", "What is the capital of Nauru?",
     "Nauru has no official capital; government offices are in the Yaren District.",
     ["Yaren", "none", "no official capital"], []),
    ("Switzerland", "What is Bern's formal status in Switzerland?",
     "Bern is the federal city (Bundesstadt); the constitution names no capital.",
     ["federal city", "Bundesstadt"], []),
]
