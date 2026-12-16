//! B1 exam content. Everything is static — the app is fully offline and has no backend.
//!
//! The texts, tasks and model answers are written for Goethe/telc-style B1 papers:
//! clear standard German, everyday and work-related topics, and tasks that require
//! more than word matching (inference, register, opinion, justification).

#[derive(Clone, Copy)]
pub struct Question {
    pub prompt: &'static str,
    pub choices: &'static [&'static str],
    pub answer: usize,
    pub hint: &'static str,
}

#[derive(Clone, Copy)]
pub struct ReadingTask {
    pub tag: &'static str,
    pub title: &'static str,
    pub minutes: u32,
    pub text: &'static str,
    pub questions: &'static [Question],
}

#[derive(Clone, Copy)]
pub struct ListeningTask {
    pub tag: &'static str,
    pub title: &'static str,
    pub context: &'static str,
    pub script: &'static str,
    pub questions: &'static [Question],
}

#[derive(Clone, Copy)]
pub struct WritingTask {
    pub tag: &'static str,
    pub title: &'static str,
    pub situation: &'static str,
    pub prompt: &'static str,
    pub checklist: &'static [&'static str],
    pub keywords: &'static [&'static str],
    pub connectors: &'static [&'static str],
    pub sample: &'static str,
    pub min_words: usize,
}

#[derive(Clone, Copy)]
pub struct SpeakingTask {
    pub tag: &'static str,
    pub title: &'static str,
    pub situation: &'static str,
    pub partner: &'static [&'static str],
    pub yours: &'static [&'static str],
    pub phrases: &'static [&'static str],
    pub prep_secs: u32,
    pub speak_secs: u32,
}

pub static READING_TASKS: &[ReadingTask] = &[
    ReadingTask {
        tag: "Arbeit & Alltag",
        title: "Vier Tage Homeoffice",
        minutes: 6,
        text: "Seit Januar arbeitet das Team von Nordlicht Digital nur noch vier Tage pro Woche im Büro. Der Freitag ist frei — aber nicht einfach verschwunden. Die Aufgaben werden auf vier Tage verteilt, und alle Mitarbeitenden haben am Freitag die Möglichkeit, sich weiterzubilden oder Projekte vorzubereiten.\n\nDie Reaktionen sind unterschiedlich. Julia, 29, findet die Regelung grossartig: „Ich habe endlich Zeit für einen Sprachkurs und komme mit neuer Energie in die Woche.\" Ihr Kollege Markus ist skeptisch. „Wenn ich am Donnerstag einen Kundentermin habe, der bis 18 Uhr dauert, fehlt mir die Zeit für die Vorbereitung am Freitag\", sagt er. Die Geschäftsführung hat deshalb eine Lösung gefunden: Wer an einem Tag besonders viel zu tun hat, kann die freie Zeit in der nächsten Woche anders legen.\n\nWichtig ist dem Unternehmen vor allem eines: Die Entscheidungen sollen nicht nur von oben kommen. In einer Umfrage im März sagten 82 Prozent der Beschäftigten, dass sie die neue Regelung beibehalten möchten. Einige wünschten sich sogar, auch die Arbeitszeiten flexibler zu gestalten.",
        questions: &[
            Question {
                prompt: "Was hat sich bei Nordlicht Digital im Januar geändert?",
                choices: &[
                    "Die Firma hat vier zusätzliche Mitarbeitende eingestellt.",
                    "Die Arbeit wird auf vier Wochentage verteilt.",
                    "Alle arbeiten seit Januar nur noch freitags.",
                    "Die Arbeitszeiten wurden jeden Tag verkürzt.",
                ],
                answer: 1,
                hint: "Achte auf den ersten Satz: Der Freitag ist frei, die Aufgaben werden auf vier Tage verteilt.",
            },
            Question {
                prompt: "Warum ist Markus skeptisch?",
                choices: &[
                    "Er hat keine Lust auf einen Sprachkurs.",
                    "Er möchte mehr Geld für Überstunden.",
                    "Lange Kundentermine lassen ihm wenig Vorbereitungszeit.",
                    "Er findet die Umfrage im März unsinnig.",
                ],
                answer: 2,
                hint: "Er nennt ein konkretes Problem: ein Kundentermin bis 18 Uhr.",
            },
            Question {
                prompt: "Was bedeutet „die freie Zeit anders legen\" im Text?",
                choices: &[
                    "Die Mitarbeitenden dürfen sich den freien Tag flexibel nehmen.",
                    "Die Firma streicht den freien Tag ganz.",
                    "Alle müssen am Freitag im Büro bleiben.",
                    "Die Arbeitszeit wird am Wochenende nachgeholt.",
                ],
                answer: 0,
                hint: "Der Satz davor spricht von einem Termin und der Lösung durch die Geschäftsführung.",
            },
            Question {
                prompt: "Welche Aussage passt zum Text?",
                choices: &[
                    "Die meisten Beschäftigten lehnen die Regelung ab.",
                    "Die Entscheidung wurde ohne die Mitarbeitenden getroffen.",
                    "Die Regelung wird von der Mehrheit befürwortet.",
                    "Julia und Markus haben dieselbe Meinung.",
                ],
                answer: 2,
                hint: "82 Prozent möchten die Regelung behalten — das ist eine klare Mehrheit.",
            },
        ],
    },
    ReadingTask {
        tag: "Formell schreiben",
        title: " Eine E-Mail an den Vermieter",
        minutes: 6,
        text: "Betreff: Heizung in Wohnung 3 — erneute Rückmeldung\n\nSehr geehrte Frau Bergmann,\n\nich wende mich heute erneut an Sie, weil die Heizung im Schlafzimmer seit dem 12. November nicht mehr richtig funktioniert. Bereits am 15. November habe ich Ihnen eine Nachricht geschickt, leider ohne Antwort.\n\nInzwischen ist die Temperatur nachts auf unter zwölf Grad gesunken. Ich habe die Heizung zweimal entlüftet, aber das Problem besteht weiterhin. Da ich seit drei Wochen erkältet bin, ist die Situation für mich ziemlich unangenehm.\n\nKönnten Sie bitte bis Freitag einen Handwerker schicken? Für Rückfragen bin ich tagsüber unter der Nummer 0170 4428899 erreichbar. Falls es früher möglich ist, wäre ich sehr dankbar.\n\nViele Grüsse\nLena Fischer",
        questions: &[
            Question {
                prompt: "Warum schreibt Lena Fischer erneut?",
                choices: &[
                    "Sie möchte einen neuen Mietvertrag unterschreiben.",
                    "Sie hat auf ihre erste Nachricht keine Antwort bekommen.",
                    "Sie will die Heizung selbst kaufen.",
                    "Sie möchte die Wohnung kündigen.",
                ],
                answer: 1,
                hint: "„Bereits am 15. November … leider ohne Antwort.\"",
            },
            Question {
                prompt: "Was hat Lena bereits versucht?",
                choices: &[
                    "Sie hat die Heizung entlüftet.",
                    "Sie hat den Vermieter angerufen.",
                    "Sie ist ausgezogen.",
                    "Sie hat einen Handwerker bezahlt.",
                ],
                answer: 0,
                hint: "„Ich habe die Heizung zweimal entlüftet …\"",
            },
            Question {
                prompt: "Um was bittet sie am Ende?",
                choices: &[
                    "Um eine Mietminderung für den ganzen Monat.",
                    "Um eine neue Telefonnummer.",
                    "Um einen Handwerker bis Freitag.",
                    "Um ein Treffen am Wochenende.",
                ],
                answer: 2,
                hint: "Die konkrete Bitte steht im dritten Absatz.",
            },
            Question {
                prompt: "Wor erkennt man, dass die E-Mail formell ist?",
                choices: &[
                    "An „Viele Grüsse\" und dem Betreff.",
                    "An „Sehr geehrte Frau Bergmann\" und „Könnten Sie bitte …\".",
                    "An der Telefonnummer.",
                    "An der Erkältung.",
                ],
                answer: 1,
                hint: "Anrede und höfliche Konjunktiv-Form sind typisch für formelle E-Mails.",
            },
        ],
    },
    ReadingTask {
        tag: "Umwelt & Meinung",
        title: "Mehrweg statt Einweg",
        minutes: 7,
        text: "In vielen Städten wird derzeit diskutiert, ob Cafés nur noch Mehrwegbecher anbieten dürfen. Die Idee klingt einfach: Ein Becher aus Keramik oder Edelstahl wird viele Male benutzt und spart deshalb Müll. Doch die Praxis ist komplizierter.\n\nEin Mehrwegbecher muss erst etwa 20 bis 30 Mal verwendet werden, bevor er tatsächlich besser ist als ein Pappbecher — das hat eine Studie der Universität Hamburg berechnet. Wenn Gäste den Becher nur einmal kaufen und ihn danach zu Hause vergessen, bringt die Regelung nichts. Deshalb setzen einige Betriebe auf Pfand: Man zahlt zwei Euro extra und bekommt das Geld zurück, wenn man den Becher zurückbringt.\n\nKritiker argumentieren, dass den Cafés zu viel Arbeit aufgebürdet wird. Das Spülen braucht Wasser und Energie, und nicht jede kleine Bäckerei hat Platz für ein Regal voller Becher. Die Stadt antwortet darauf mit einer Übergangsfrist von einem Jahr und einer Beratung für Betriebe.\n\nIch persönlich finde den Ansatz sinnvoll, aber nur in Kombination mit guter Aufklärung. Wer den Nutzen versteht, nimmt den Becher auch wirklich mit.",
        questions: &[
            Question {
                prompt: "Wann ist ein Mehrwegbecher laut Studie sinnvoll?",
                choices: &[
                    "Schon nach einmaligem Gebrauch.",
                    "Nach ungefähr 20 bis 30 Benutzungen.",
                    "Nur im Sommer.",
                    "Nie — Pappbecher sind immer besser.",
                ],
                answer: 1,
                hint: "Die Zahl steht direkt im zweiten Absatz.",
            },
            Question {
                prompt: "Warum wird Pfand erhoben?",
                choices: &[
                    "Damit die Becher zurückgegeben werden.",
                    "Um die Kaffeesorte zu finanzieren.",
                    "Weil die Stadt Steuern braucht.",
                    "Damit die Gäste schneller bezahlen.",
                ],
                answer: 0,
                hint: "Man bekommt das Geld zurück, wenn man den Becher zurückbringt.",
            },
            Question {
                prompt: "Was ist ein Argument der Kritiker?",
                choices: &[
                    "Mehrwegbecher sind zu teuer für Gäste.",
                    "Das Spülen kostet Wasser und Energie und braucht Platz.",
                    "Die Studie ist erfunden.",
                    "Die Becher sehen nicht gut aus.",
                ],
                answer: 1,
                hint: "Sie nennen Spülen, Wasser, Energie und fehlenden Platz.",
            },
            Question {
                prompt: "Was ist die Meinung des Autors?",
                choices: &[
                    "Er lehnt Mehrwegbecher grundsätzlich ab.",
                    "Er hält die Regelung für sinnvoll, wenn man die Leute informiert.",
                    "Er will die Cafés schliessen.",
                    "Er findet Pfand überflüssig.",
                ],
                answer: 1,
                hint: "Der letzte Satz nennt „sinnvoll, aber nur in Kombination mit guter Aufklärung\".",
            },
        ],
    },
    ReadingTask {
        tag: "Wohnen & Alltag",
        title: "Die Anmeldung in der neuen Stadt",
        minutes: 6,
        text: "Nach dem Umzug von Köln nach Leipzig hat Lena vieles zu erledigen. Als Erstes geht sie zum Bürgeramt, denn innerhalb von zwei Wochen muss sie ihre neue Adresse anmelden. Sie hat einen Termin um 9:15 Uhr erhalten und bringt ihren Personalausweis sowie die Wohnungsgeberbestätigung mit. Die Vermieterin hat ihr das Formular schon vor dem Einzug gegeben.\n\nIm Bürgeramt ist es ruhig. Die Sachbearbeiterin prüft die Unterlagen und fragt, ob Lena allein wohnt. „Ja, aber mein Partner zieht im nächsten Monat nach\", antwortet sie. „Dann muss er sich selbst melden\", sagt die Frau. Nach zehn Minuten hat Lena die Meldebescheinigung in der Hand.\n\nDanach erledigt sie noch zwei Dinge: Sie lässt ihren Briefkasten mit dem neuen Namen beschriften und fragt in der Bibliothek nach einer Karte. Die Bibliothekarin erklärt ihr, dass sie mit der Meldebescheinigung sofort eine Karte bekommen kann. „Ohne Anmeldung geht es leider nicht\", sagt sie. Lena ist froh, dass sie den Termin so früh genommen hat.",
        questions: &[
            Question {
                prompt: "Warum geht Lena zum Bürgeramt?",
                choices: &[
                    "Weil sie einen neuen Pass braucht.",
                    "Weil sie ihre neue Adresse anmelden muss.",
                    "Weil sie die Steuererklärung abgeben will.",
                    "Weil sie ihre Wohnung kündigen will.",
                ],
                answer: 1,
                hint: "Der erste Absatz nennt eine Frist von zwei Wochen nach dem Umzug.",
            },
            Question {
                prompt: "Was bringt Lena zum Termin mit?",
                choices: &[
                    "Nur ihren Personalausweis.",
                    "Den Mietvertrag und ein Foto.",
                    "Personalausweis und Wohnungsgeberbestätigung.",
                    "Die Meldebescheinigung der Vermieterin.",
                ],
                answer: 2,
                hint: "Sie hat zwei Dokumente dabei — das zweite stammt von der Vermieterin.",
            },
            Question {
                prompt: "Was sagt die Sachbearbeiterin über den Partner?",
                choices: &[
                    "Er muss sich nicht anmelden.",
                    "Er muss sich selbst melden.",
                    "Er muss nach Köln zurückziehen.",
                    "Er bekommt die Meldebescheinigung direkt.",
                ],
                answer: 1,
                hint: "„Dann muss er sich selbst melden\" — die Antwort steht im zweiten Absatz.",
            },
            Question {
                prompt: "Warum bekommt Lena die Bibliothekskarte sofort?",
                choices: &[
                    "Weil sie schon eine alte Karte hatte.",
                    "Weil sie den Namen auf dem Briefkasten geändert hat.",
                    "Weil sie die Meldebescheinigung vorlegt.",
                    "Weil die Bibliothekarin sie von früher kennt.",
                ],
                answer: 2,
                hint: "„Ohne Anmeldung geht es leider nicht\" — mit dem Nachweis geht es schnell.",
            },
        ],
    },
    ReadingTask {
        tag: "Gesundheit",
        title: "Schlaf, Stress und kleine Gewohnheiten",
        minutes: 7,
        text: "Viele Menschen glauben, man brauche nur mehr Stunden im Bett, um erholt aufzuwachen. Forscher der Universität Zürich haben jedoch festgestellt, dass die Regelmässigkeit wichtiger ist als die Dauer. Wer jeden Tag zur gleichen Zeit aufsteht, schläft nach einigen Wochen tiefer — auch wenn die Nacht manchmal kürzer ist.\n\nEin weiterer Faktor ist das Licht. Das Handy kurz vor dem Schlafen zu benutzen, verschiebt die innere Uhr. Die Forscher empfehlen deshalb, Bildschirme mindestens 30 Minuten vor dem Zubettgehen wegzulegen. Stattdessen hilft ein kurzer Spaziergang oder ein Buch.\n\nInteressant ist auch der Blick auf das Wochenende: Wer am Samstag und Sonntag zwei Stunden länger schläft, fühlt sich oft am Montag müder. Der Körper muss sich dann neu einstellen. „Lieber jeden Tag 20 Minuten mehr als am Wochenende nachholen\", sagt die Studienleiterin.\n\nNicht jede Empfehlung passt zu jedem. Wer nachts oft wach liegt, sollte zusätzlich mit dem Hausarzt sprechen. Schlafstörungen können ernste Ursachen haben und gehören nicht einfach mit einer Tablette behandelt.",
        questions: &[
            Question {
                prompt: "Was ist laut der Studie wichtiger als die Schlafdauer?",
                choices: &[
                    "Die Regelmässigkeit.",
                    "Die Zahl der Tabletten.",
                    "Das Wochenende.",
                    "Ein dunkles Zimmer.",
                ],
                answer: 0,
                hint: "Der erste Absatz nennt die Regelmässigkeit direkt.",
            },
            Question {
                prompt: "Was empfehlen die Forscher vor dem Schlafengehen?",
                choices: &[
                    "Bildschirme 30 Minuten wegzulegen.",
                    "Noch länger im Bett zu bleiben.",
                    "Eine Tasse Kaffee zu trinken.",
                    "Fernsehen bis 23 Uhr.",
                ],
                answer: 0,
                hint: "Der zweite Absatz spricht vom Licht und den Bildschirmen.",
            },
            Question {
                prompt: "Warum ist man am Montag oft müde nach langem Ausschlafen?",
                choices: &[
                    "Weil man zu wenig gegessen hat.",
                    "Weil die Nacht zu kurz war.",
                    "Weil sich der Körper neu einstellen muss.",
                    "Weil man am Sonntag zu früh war.",
                ],
                answer: 2,
                hint: "Der dritte Absatz erklärt das mit der inneren Uhr.",
            },
            Question {
                prompt: "Wann sollte man laut Text den Hausarzt aufsuchen?",
                choices: &[
                    "Bei gelegentlichem Schnarchen.",
                    "Wenn man früh aufsteht.",
                    "Wenn man am Wochenende schläft.",
                    "Wenn man nachts oft wach liegt.",
                ],
                answer: 3,
                hint: "Der letzte Absatz nennt Schlafstörungen und den Hausarzt.",
            },
        ],
    },
    ReadingTask {
        tag: "Arbeit & Beruf",
        title: "Die Bewerbung",
        minutes: 6,
        text: "Auf eine Stelle in einem mittelständischen Betrieb bewerben sich im Schnitt mehr als 60 Menschen. Da reicht es nicht, den Lebenslauf schnell zu ergänzen. Die Personalberaterin Frau Hübner empfiehlt, jede Bewerbung an das Unternehmen anzupassen. „Schreiben Sie nicht nur, dass Sie flexibel und teamfähig sind — zeigen Sie es anhand eines Projekts\", sagt sie.\n\nWichtig ist auch die Form. Ein Anschreiben sollte maximal eine Seite lang sein und mit der konkreten Stelle beginnen. Der Lebenslauf gehört chronologisch, das Aktuellste zuerst. Fotos sind in Deutschland zwar nicht mehr Pflicht, werden aber oft noch erwartet.\n\nEin häufiger Fehler ist die Wahl des Ansprechpartners. Wenn kein Name genannt ist, sollte man telefonisch nachfragen, statt nur „Sehr geehrte Damen und Herren\" zu schreiben. Noch schlimmer ist es, den Firmennamen im Anschreiben zu vergessen.\n\nZum Schluss rät Frau Hübner, die fertige Bewerbung von einer anderen Person lesen zu lassen. Fremde Augen sehen Tippfehler, die man selbst nicht mehr bemerkt.",
        questions: &[
            Question {
                prompt: "Was rät Frau Hübner zu Behauptungen wie „teamfähig\"?",
                choices: &[
                    "Man sollte sie besonders oft wiederholen.",
                    "Man sollte sie weglassen und Beispiele zeigen.",
                    "Man sollte sie ins Foto schreiben.",
                    "Man sollte sie nur mündlich sagen.",
                ],
                answer: 1,
                hint: "Sie empfiehlt, Fähigkeiten an einem Projekt zu zeigen.",
            },
            Question {
                prompt: "Wie lang soll das Anschreiben höchstens sein?",
                choices: &[
                    "Eine Seite.",
                    "Zwei Seiten.",
                    "Vier Sätze.",
                    "Eine halbe Seite.",
                ],
                answer: 0,
                hint: "Der zweite Absatz nennt die maximale Länge.",
            },
            Question {
                prompt: "Was ist laut Text besonders schlimm?",
                choices: &[
                    "Ein Foto im Lebenslauf.",
                    "Ein chronologischer Lebenslauf.",
                    "Den Firmennamen im Anschreiben vergessen.",
                    "Ein Telefonanruf bei der Firma.",
                ],
                answer: 2,
                hint: "„Noch schlimmer ist es …\" leitet diesen Fehler ein.",
            },
            Question {
                prompt: "Warum eine andere Person lesen lassen?",
                choices: &[
                    "Weil sie den Lebenslauf schreibt.",
                    "Weil sie Tippfehler findet.",
                    "Weil sie den Brief unterschreibt.",
                    "Weil sie die Firma anruft.",
                ],
                answer: 1,
                hint: "Der letzte Satz spricht von Tippfehlern.",
            },
        ],
    },
    ReadingTask {
        tag: "Reisen & Kultur",
        title: "Ein Wochenende in Hamburg",
        minutes: 6,
        text: "Für ein langes Wochenende haben wir Hamburg gewählt. Freitagnachmittag sind wir mit dem Zug angereist — die Fahrt dauerte gut drei Stunden, und unser Ticket kostete 39 Euro pro Person. Unser Hotel lag in der Nähe des Hafens, aber leider direkt an einer lauten Straße.\n\nAm Samstagmorgen haben wir zuerst den Fischmarkt besucht. Er öffnet schon um fünf Uhr, und gegen sieben Uhr ist es am schönsten. Danach gab es Kaffee und ein Frühstücksbrötchen in einer kleinen Bäckerei. Der Nachmittag gehörte einem Museum; der Eintritt war überraschend günstig, nur zwölf Euro.\n\nAm Sonntag war das Wetter schlecht. Statt einer Hafenrundfahrt haben wir uns eine Ausstellung im Kunsthaus angesehen und abends in einem Restaurant am Wasser gegessen. Die Rechnung war höher als erwartet, aber das Essen war ausgezeichnet.\n\nNächstes Mal würden wir länger bleiben. Zwei Tage reichen kaum, wenn man die Stadt wirklich kennenlernen will.",
        questions: &[
            Question {
                prompt: "Wie viel kostete das Zugticket?",
                choices: &["19 Euro.", "29 Euro.", "39 Euro.", "49 Euro."],
                answer: 2,
                hint: "Der erste Absatz nennt den Preis pro Person.",
            },
            Question {
                prompt: "Wann ist der Fischmarkt am schönsten?",
                choices: &[
                    "Um fünf Uhr.",
                    "Gegen sieben Uhr.",
                    "Um neun Uhr.",
                    "Am Nachmittag.",
                ],
                answer: 1,
                hint: "Er öffnet früh, aber der schönste Zeitpunkt ist später genannt.",
            },
            Question {
                prompt: "Warum gab es keine Hafenrundfahrt?",
                choices: &[
                    "Das Wetter war schlecht.",
                    "Das Boot war zu teuer.",
                    "Sie hatten keine Zeit.",
                    "Der Hafen war geschlossen.",
                ],
                answer: 0,
                hint: "Der dritte Absatz beginnt mit dem Wetter am Sonntag.",
            },
            Question {
                prompt: "Was sagen die Reisenden am Ende?",
                choices: &[
                    "Hamburg ist zu teuer.",
                    "Sie kommen nie wieder.",
                    "Zwei Tage reichen nicht aus.",
                    "Das Museum war langweilig.",
                ],
                answer: 2,
                hint: "„Zwei Tage reichen kaum\" ist ihre Schlussfolgerung.",
            },
        ],
    },
];

pub static LISTENING_TASKS: &[ListeningTask] = &[
    ListeningTask {
        tag: "Telefonat",
        title: "Ein Termin beim Arzt",
        context: "Du rufst eine Praxis an. Höre dir das Gespräch an und beantworte die Fragen.",
        script: "Guten Tag, Praxis Dr. Neumann, hier ist Frau Kramer am Telefon. — Guten Tag, ich hätte gern einen Termin, weil ich seit drei Tagen Halsschmerzen habe. — Grossartig, dann hätten wir heute Nachmittag um vier Uhr einen Termin, würde das passen? — Heute um vier ist leider schwierig, ich bin bis fünf bei der Arbeit. — Dann hätten wir morgen früh um halb neun einen freien Slot. Oder Freitag um zehn. — Morgen halb neun ist perfekt, danke schön. — Gut, dann tragen wir Sie für morgen, 8:30 Uhr ein. Bitte bringen Sie Ihre Versichertenkarte mit. Falls sich Ihre Symptome verschlimmern, rufen Sie bitte nochmal an. — Alles klar, vielen Dank. Auf Wiederhören. — Auf Wiederhören.",
        questions: &[
            Question {
                prompt: "Warum ruft die Person an?",
                choices: &[
                    "Weil sie eine Rechnung bezahlen will.",
                    "Weil sie Halsschmerzen hat.",
                    "Weil sie die Öffnungszeiten erfragen will.",
                    "Weil sie einen Freund abholen will.",
                ],
                answer: 1,
                hint: "„… weil ich seit drei Tagen Haltschmerzen habe.\"",
            },
            Question {
                prompt: "Welchen Termin nimmt die Person an?",
                choices: &[
                    "Heute um 16 Uhr.",
                    "Morgen um 8:30 Uhr.",
                    "Freitag um 10 Uhr.",
                    "Heute um 17 Uhr.",
                ],
                answer: 1,
                hint: "„Morgen halb neun ist perfekt\" — halb neun ist 8:30.",
            },
            Question {
                prompt: "Was soll die Person mitbringen?",
                choices: &[
                    "Ein Rezept.",
                    "Die Versichertenkarte.",
                    "Ein Fieberthermometer.",
                    "Bargeld.",
                ],
                answer: 1,
                hint: "„Bitte bringen Sie Ihre Versichertenkarte mit.\"",
            },
        ],
    },
    ListeningTask {
        tag: "Durchsage",
        title: "Verspätung am Bahnhof",
        context: "Du bist am Bahnhof und hörst eine Ansage. Achte auf Zeiten und Gleise.",
        script: "Achtung, bitte beachten Sie folgende Durchsage. Der InterCity 2045 von Hamburg nach München, planmässige Abfahrt 14:12 ab Gleis 7, hat aktuell 25 Minuten Verspätung. Der neue Abfahrtszeitpunkt ist 14:37. Das Gleis bleibt voraussichtlich Gleis 7, bitte prüfen Sie jedoch die Anzeigetafel. Fahrgäste mit Anschluss nach Augsburg bitten wir, sich an der Information im Empfangsgebäude zu melden. Wir bitten um Ihr Verständnis für die Unannehmlichkeiten. — Und eine zweite Durchsage: Der Regionalzug nach Freiburg, Gleis 3, fährt wie geplant um 14:20.",
        questions: &[
            Question {
                prompt: "Wie gross ist die Verspätung des InterCity?",
                choices: &[
                    "12 Minuten.",
                    "20 Minuten.",
                    "25 Minuten.",
                    "37 Minuten.",
                ],
                answer: 2,
                hint: "„… hat aktuell 25 Minuten Verspätung.\"",
            },
            Question {
                prompt: "Wann fährt der Zug jetzt ab?",
                choices: &[
                    "Um 14:12.",
                    "Um 14:20.",
                    "Um 14:37.",
                    "Um 15:02.",
                ],
                answer: 2,
                hint: "Der neue Abfahrtszeitpunkt wurde genannt.",
            },
            Question {
                prompt: "Was sollen Fahrgäste mit Anschluss nach Augsburg tun?",
                choices: &[
                    "Ein neuen Zug kaufen.",
                    "Sich an der Information melden.",
                    "Zu Gleis 3 gehen.",
                    "Den Zug verlassen.",
                ],
                answer: 1,
                hint: "„… bitten wir, sich an der Information … zu melden.\"",
            },
        ],
    },
    ListeningTask {
        tag: "Podcast",
        title: "Tipps für die Prüfung",
        context: "Ein kurzer Podcast über B1-Vorbereitung. Höre zu und wähle die richtigen Antworten.",
        script: "Willkommen bei „Sprache unterwegs\". Heute geht es um die B1-Prüfung. Viele Lernende glauben, man müsste möglichst viele Wörter kennen. Wichtiger ist jedoch, dass man die bekannten Wörter sicher benutzen kann. Mein Tipp: Lernen Sie Wörter immer in einem Satz, nicht allein. Zum Beispiel nicht nur „die Erfahrung\", sondern „Ich habe Erfahrung mit Kindern.\" In der Prüfung zählt ausserdem, dass Sie Ihre Meinung begründen können. Sagen Sie nicht nur „Ich finde das gut\", sondern erklären Sie warum. Und noch etwas: Sprechen Sie jeden Tag ein paar Minuten laut, auch wenn niemand zuhört. Das hilft mehr als eine Stunde am Wochenende. Viel Erfolg bei Ihrer Vorbereitung!",
        questions: &[
            Question {
                prompt: "Was ist laut dem Sprecher am wichtigsten?",
                choices: &[
                    "Sehr viele Wörter lernen.",
                    "Bekannte Wörter sicher benutzen.",
                    "Nur am Wochenende lernen.",
                    "Die Prüfung verschieben.",
                ],
                answer: 1,
                hint: "„Wichtiger ist jedoch, dass man die bekannten Wörter sicher benutzen kann.\"",
            },
            Question {
                prompt: "Warum Wörter im Satz lernen?",
                choices: &[
                    "Weil es schneller geht.",
                    "Weil man sie dann besser anwenden kann.",
                    "Weil der Lehrer es verlangt.",
                    "Weil es weniger Wörter sind.",
                ],
                answer: 1,
                hint: "Das Beispiel mit „Erfahrung\" zeigt den Zusammenhang.",
            },
            Question {
                prompt: "Welchen Tipp gibt der Sprecher zum Sprechen?",
                choices: &[
                    "Nur in der Prüfung sprechen.",
                    "Täglich ein paar Minuten laut sprechen.",
                    "Leise lesen.",
                    "Nur mit Lehrern sprechen.",
                ],
                answer: 1,
                hint: "„Sprechen Sie jeden Tag ein paar Minuten laut …\"",
            },
        ],
    },
    ListeningTask {
        tag: "Einkaufen",
        title: "Beim Bäcker",
        context: "Du kaufst etwas für das Frühstück. Achte auf Mengen und Preise.",
        script: "Guten Morgen, was darf es sein? — Ich hätte gern zwei Brötchen und ein Stück Apfelkuchen, bitte. — Möchten Sie die Brötchen mit Marmelade oder pur? — Pur, danke. Und der Kuchen ist frisch? — Ja, heute Morgen gebacken. Das macht zusammen sechs Euro achtzig. — Hier sind sieben Euro. — Danke, dann bekommen Sie zwanzig Cent zurück. — Stimmt, danke. Haben Sie auch Kaffee? — Ja, aber erst ab acht Uhr. Es ist jetzt halb acht. — Dann warte ich noch kurz. Vielen Dank!",
        questions: &[
            Question {
                prompt: "Was kauft die Kundin?",
                choices: &[
                    "Zwei Brötchen und Apfelkuchen.",
                    "Drei Brötchen und Marmelade.",
                    "Nur Kaffee und Kuchen.",
                    "Ein Brot und zwei Kuchen.",
                ],
                answer: 0,
                hint: "„Zwei Brötchen und ein Stück Apfelkuchen\" — die Marmelade wird abgelehnt.",
            },
            Question {
                prompt: "Wie viel kostet der Einkauf insgesamt?",
                choices: &["4,80 Euro.", "6,80 Euro.", "7,20 Euro.", "5,60 Euro."],
                answer: 1,
                hint: "Die Verkäuferin nennt „sechs Euro achtzig\".",
            },
            Question {
                prompt: "Warum wartet die Kundin mit dem Kaffee?",
                choices: &[
                    "Der Kaffee ist zu heiss.",
                    "Sie hat kein Geld mehr.",
                    "Kaffee gibt es erst ab acht Uhr.",
                    "Die Bäckerei ist geschlossen.",
                ],
                answer: 2,
                hint: "„Aber erst ab acht Uhr\" — es ist erst halb acht.",
            },
        ],
    },
    ListeningTask {
        tag: "Durchsage",
        title: "Die Wettervorhersage",
        context: "Du hörst den Wetterbericht für die nächsten drei Tage.",
        script: "Und jetzt das Wetter für die nächsten Tage. Heute Nachmittag bleibt es bewölkt, am Abend kann es in der Mitte des Landes leicht regnen. Die Temperaturen liegen bei 14 bis 17 Grad. Morgen sieht es besser aus: viel Sonne und 20 Grad, nur im Norden weht ein kühler Wind. Am Sonntag ziehen Wolken auf, und ab Nachmittag ist mit Gewittern zu rechnen. Wer also ein Picknick plant, sollte es auf Samstag legen. Im Gebirge liegt übrigens noch Schnee — dort sind nur acht Grad. Vielen Dank, das war der Wetterbericht.",
        questions: &[
            Question {
                prompt: "Was wird heute Abend erwartet?",
                choices: &[
                    "Viel Sonne.",
                    "Ein Gewitter im Süden.",
                    "Leichter Regen in der Mitte des Landes.",
                    "Schnee im Norden.",
                ],
                answer: 2,
                hint: "Der erste Satz nennt Regen in der Mitte des Landes.",
            },
            Question {
                prompt: "Für welchen Tag empfiehlt der Sprecher ein Picknick?",
                choices: &["Freitag.", "Samstag.", "Sonntagvormittag.", "Sonntagnachmittag."],
                answer: 1,
                hint: "„Wer ein Picknick plant, sollte es auf Samstag legen.\"",
            },
            Question {
                prompt: "Wie ist das Wetter im Gebirge?",
                choices: &[
                    "20 Grad und Sonne.",
                    "14 bis 17 Grad.",
                    "Gewitter ab Nachmittag.",
                    "Noch Schnee und nur acht Grad.",
                ],
                answer: 3,
                hint: "Der letzte Satz vor der Verabschiedung nennt Schnee.",
            },
        ],
    },
    ListeningTask {
        tag: "Nachricht",
        title: "Ein Termin wird verschoben",
        context: "Sabine hat eine Nachricht hinterlassen. Höre gut auf die Uhrzeiten.",
        script: "Hallo Thomas, hier ist Sabine. Ich rufe zurück, weil ich morgen unseren Termin nicht wahrnehmen kann. Der Zug von München hat eine halbe Stunde Verspätung, und ich komme erst um 11:30 statt um 11 Uhr an. Würde es dir möglich sein, uns auf 12 Uhr zu verschieben? Ich habe im Büro am Nachmittag noch einen anderen Termin, aber zwölf Uhr sollte passen. Falls das nicht geht, ruf mich bitte auf dem Handy an — die Nummer hast du ja. Ich schicke dir auch noch eine E-Mail mit den Unterlagen. Bis morgen!",
        questions: &[
            Question {
                prompt: "Warum ruft Sabine an?",
                choices: &[
                    "Weil sie den Termin absagen will.",
                    "Weil ihr Zug Verspätung hat.",
                    "Weil sie eine neue Nummer hat.",
                    "Weil sie im Büro bleiben muss.",
                ],
                answer: 1,
                hint: "„Der Zug von München hat eine halbe Stunde Verspätung.\"",
            },
            Question {
                prompt: "Welche neue Uhrzeit schlägt sie vor?",
                choices: &["11:30 Uhr.", "12:00 Uhr.", "13:00 Uhr.", "10:30 Uhr."],
                answer: 1,
                hint: "„Würde es dir möglich sein, uns auf 12 Uhr zu verschieben?\"",
            },
            Question {
                prompt: "Was schickt sie noch?",
                choices: &[
                    "Ein Foto vom Zug.",
                    "Eine Rechnung.",
                    "Eine E-Mail mit den Unterlagen.",
                    "Ein Paket mit Büchern.",
                ],
                answer: 2,
                hint: "Der vorletzte Satz nennt die E-Mail.",
            },
        ],
    },
    ListeningTask {
        tag: "Podcast",
        title: "Entspannt mit dem Zug reisen",
        context: "Ein Podcast mit drei Tipps für Bahnreisen.",
        script: "Willkommen zurück bei „Unterwegs\". Heute: Bahnreisen entspannt planen. Erstens: Wer früh bucht, zahlt deutlich weniger. Der Unterschied zwischen einem Ticket zwei Wochen vorher und einem am selben Tag kann über 40 Euro betragen. Zweitens: Achten Sie auf Umsteigeverbindungen. Fünf Minuten Umsteigezeit sind zu knapp, besonders wenn der erste Zug Verspätung hat. Planen Sie mindestens 15 Minuten ein. Drittens: Nehmen Sie etwas zu essen mit. Im Zug ist das Angebot teuer, und der Bäcker am Bahnhof hat manchmal schon geschlossen. Und noch ein Tipp: Wer oft fährt, sollte eine Bahncard prüfen — ab etwa vier Fahrten im Jahr lohnt sie sich.",
        questions: &[
            Question {
                prompt: "Wann zahlt man weniger für das Ticket?",
                choices: &[
                    "Wenn man am Reisetag kauft.",
                    "Wenn man früh bucht.",
                    "Wenn man am Bahnhof bezahlt.",
                    "Wenn man eine Bahncard hat.",
                ],
                answer: 1,
                hint: "Der erste Tipp spricht von früher Buchung.",
            },
            Question {
                prompt: "Warum mindestens 15 Minuten Umsteigezeit?",
                choices: &[
                    "Weil die Züge langsamer fahren.",
                    "Weil man sonst kein Ticket bekommt.",
                    "Wegen möglicher Verspätungen.",
                    "Weil der Bäcker schliesst.",
                ],
                answer: 2,
                hint: "Fünf Minuten sind zu knapp, wenn der erste Zug zu spät kommt.",
            },
            Question {
                prompt: "Wann lohnt sich eine Bahncard laut Sprecher?",
                choices: &[
                    "Ab einer Fahrt im Jahr.",
                    "Ab etwa vier Fahrten im Jahr.",
                    "Nur im Sommer.",
                    "Nur für Fernzüge.",
                ],
                answer: 1,
                hint: "Der letzte Satz nennt eine Zahl.",
            },
        ],
    },
];

pub static WRITING_TASKS: &[WritingTask] = &[
    WritingTask {
        tag: "Formell",
        title: "Beschwerde im Online-Shop",
        situation: "Du hast vor drei Wochen eine Jacke bestellt. Die Lieferung kam beschädigt an, und der Kundenservice hat noch nicht geantwortet.",
        prompt: "Schreibe eine E-Mail an den Kundenservice. Beschreibe das Problem, erwähne die Bestellnummer und bitte um eine Lösung.",
        checklist: &[
            "Formelle Anrede und höfliche Schlussformel",
            "Problem und Datum deutlich beschreiben",
            "Bestellnummer oder Details nennen",
            "Konkrete Bitte formulieren",
        ],
        keywords: &["bestellt", "beschädigt", "Bestellnummer", "Lösung", "bitte", "antworten"],
        connectors: &["weil", "deshalb", "außerdem", "trotzdem", "sehr geehrte"],
        sample: "Sehr geehrte Damen und Herren,\n\nvor drei Wochen habe ich bei Ihnen eine Jacke bestellt. Die Lieferung ist letzte Woche angekommen, aber der Stoff war an beiden Ärmeln beschädigt. Leider habe ich auf meine E-Mail vom 12. November noch keine Antwort erhalten.\n\nMeine Bestellnummer ist B-44719. Ich bitte Sie deshalb um einen Austausch oder eine Rückerstattung des Kaufpreises. Fotos der Beschädigung habe ich beigefügt.\n\nÜber eine schnelle Rückmeldung würde ich mich freuen.\n\nMit freundlichen Grüßen\nLena Fischer",
        min_words: 80,
    },
    WritingTask {
        tag: "Informell",
        title: "Ein Brief an einen Freund",
        situation: "Dein Freund fragt dich, wie dein letzter Urlaub war und was du als Nächstes planst.",
        prompt: "Schreibe eine E-Mail an deinen Freund. Erzähle vom Urlaub, begründe, was dir gefallen hat, und stelle eine Frage.",
        checklist: &[
            "Informelle Anrede",
            "Urlaub und ein konkretes Detail beschreiben",
            "Meinung begründen",
            "Frage am Ende",
        ],
        keywords: &["Urlaub", "schön", "weil", "planen", "dir", "wie"],
        connectors: &["weil", "außerdem", "deshalb", "trotzdem", "obwohl"],
        sample: "Hallo Mia,\n\nwie geht es dir? Ich bin gerade aus dem Urlaub zurück und wollte dir sofort erzählen, wie schön es war. Wir waren fünf Tage in den Bergen, und das Wetter war fast jeden Tag sonnig.\n\nAm besten hat mir die Wanderung am zweiten Tag gefallen, weil wir oben eine kleine Hütte mit selbstgemachtem Kuchen gefunden haben. Außerdem war es dort so ruhig — das hat mir wirklich gutgetan.\n\nJetzt plane ich schon den nächsten Trip. Was machst du im Dezember? Vielleicht können wir uns mal wieder treffen.\n\nLiebe Grüße\nDein Alex",
        min_words: 80,
    },
    WritingTask {
        tag: "Meinung",
        title: "Sollten Handys in der Schule verboten werden?",
        situation: "Deine Schule diskutiert ein Handyverbot im Unterricht.",
        prompt: "Schreibe einen kurzen Text: Welche Meinung hast du? Nenne zwei Argumente und ein Gegenargument.",
        checklist: &[
            "Klare Meinung am Anfang",
            "Zwei Argumente mit Beispielen",
            "Ein Gegenargument und deine Reaktion",
            "Zusammenfassender Schlusssatz",
        ],
        keywords: &["Meinung", "Argument", " weil ", "einverstanden", "Schule", "Lernen"],
        connectors: &["meiner Meinung nach", "einerseits", "andererseits", "obwohl", "deshalb"],
        sample: "Meiner Meinung nach sollten Handys im Unterricht verboten werden, aber nicht auf dem ganzen Schulgelände.\n\nEinerseits lenken die Geräte ab. Wenn eine Nachricht kommt, schaut man sofort drauf, und die Konzentration ist weg. Andererseits können Handys auch nützlich sein: In der fünften Stunde haben wir letzte Woche ein Wörterbuch auf dem Handy benutzt, weil unsere Bücher nicht aktuell waren.\n\nObwohl es also gute Argumente dafür gibt, finde ich, dass die Nachteile im Unterricht überwiegen. In den Pausen sollte man sie aber benutzen dürfen.",
        min_words: 90,
    },
    WritingTask {
        tag: "Informell",
        title: "Einladung zum Geburtstag",
        situation: "Du feierst deinen Geburtstag und lädst eine Freundin ein. Nenne Datum, Uhrzeit, Ort und worum du dich kümmern wirst.",
        prompt: "Schreibe eine kurze E-Mail. Beschreibe das Programm und frage, ob sie kommen kann.",
        checklist: &[
            "Lockere Anrede",
            "Datum, Uhrzeit und Ort nennen",
            "Ein oder zwei Details zum Programm",
            "Bitte um Rückmeldung",
        ],
        keywords: &["Geburtstag", "Uhr", "bei mir", "freue", "kommen", "bis"],
        connectors: &["und", "weil", "außerdem", "deshalb", "wenn"],
        sample: "Hallo Nele,\n\nNächste Woche ist es so weit: Ich werde 25! Ich feiere am Samstag, dem 14. Juni, ab 17 Uhr bei mir in der Wohnung. Es gibt Kuchen, und wir können zusammen grillen, wenn das Wetter mitspielt.\n\nIch freue mich riesig, dich dabei zu haben. Bring gern deine Lieblingsmusik mit!\n\nKannst du bis Freitag kurz Bescheid geben, ob du kommen kannst?\n\nLiebe Grüße\nDeine Mira",
        min_words: 70,
    },
    WritingTask {
        tag: "Formell",
        title: "Anfrage an die Bibliothek",
        situation: "Du möchtest einen Deutschkurs in der Stadtbibliothek besuchen und hast Fragen zu Zeiten und Gebühren.",
        prompt: "Schreibe eine formelle E-Mail mit zwei konkreten Fragen. Erkläre kurz, warum du dich interessierst.",
        checklist: &[
            "Formelle Anrede",
            "Anlass kurz erklären",
            "Zwei klare Fragen formulieren",
            "Höfliche Schlussformel",
        ],
        keywords: &["Deutschkurs", "Öffnungszeiten", "Gebühr", "bitte", "interessiere", "Vielen Dank"],
        connectors: &["da", "deshalb", "außerdem", "weil", "für"],
        sample: "Sehr geehrte Damen und Herren,\n\nich bin vor kurzem nach Leipzig gezogen und möchte meinen Deutschkenntnissen auf B1-Niveau weiterhelfen. In Ihrer Broschüre habe ich gelesen, dass Sie Kurse anbieten.\n\nKönnen Sie mir bitte mitteilen, an welchen Tagen der Kurs stattfindet und wie hoch die Gebühr für drei Monate ist? Außerdem würde ich gern wissen, ob man sich online anmelden kann.\n\nVielen Dank im Voraus für Ihre Hilfe.\n\nMit freundlichen Grüßen\nLena Fischer",
        min_words: 80,
    },
    WritingTask {
        tag: "Meinung",
        title: "Sollten Städte autofrei werden?",
        situation: "In deiner Stadt wird über eine autofreie Innenstadt diskutiert.",
        prompt: "Nimm Stellung. Nenne zwei Gründe dafür, ein Argument dagegen und einen konkreten Vorschlag.",
        checklist: &[
            "Meinung direkt am Anfang",
            "Zwei Argumente mit Beispielen",
            "Gegenargument und Reaktion",
            "Konkreter Vorschlag zum Schluss",
        ],
        keywords: &["Meinung", "Luft", "verkehr", "obwohl", "Vorschlag", "Bürger"],
        connectors: &["meiner Meinung nach", "einerseits", "andererseits", "obwohl", "deshalb"],
        sample: "Meiner Meinung nach sollte die Innenstadt weitgehend autofrei werden, aber mit sinnvollen Ausnahmen.\n\nEinerseits ist die Luft in vielen Städten belastet. Weniger Autos bedeuten weniger Abgase und mehr Platz für Bäume und Radwege. Andererseits sind manche Menschen auf das Auto angewiesen, zum Beispiel Handwerker mit schwerem Werkzeug oder ältere Bürgerinnen und Bürger.\n\nObwohl das schwierig ist, finde ich: Die Vorteile überwiegen. Mein Vorschlag wäre eine Zone, in der nur Anlieferungen am frühen Morgen erlaubt sind. So bleibt die Stadt lebendig, ohne dass der Verkehr alles blockiert.",
        min_words: 90,
    },
];

pub static SPEAKING_TASKS: &[SpeakingTask] = &[
    SpeakingTask {
        tag: "Smalltalk",
        title: "Sich vorstellen",
        situation: "Du bist neu in einem Sprachkurs. Dein Partner begrüßt dich und fragt nach deinem Hintergrund.",
        partner: &[
            "Hallo! Ich bin Sara. Wie heißt du?",
            "Schön, dich kennenzulernen. Woher kommst du?",
            "Und was machst du beruflich?",
        ],
        yours: &[
            "Begrüße Sara und nenne deinen Namen.",
            "Sag, woher du kommst, und wie lange du schon Deutsch lernst.",
            "Erzähle kurz von deinem Beruf oder deinem Studium.",
        ],
        phrases: &[
            "Schön, dich kennenzulernen.",
            "Ich komme aus … und wohne seit … in …",
            "Ich lerne Deutsch, weil …",
            "Beruflich arbeite ich als …",
        ],
        prep_secs: 20,
        speak_secs: 45,
    },
    SpeakingTask {
        tag: "Alltag",
        title: "Reklamation im Geschäft",
        situation: "Du hast einen kaputten Kopfhörer gekauft und möchtest ihn umtauschen. Die Verkäuferin hilft dir.",
        partner: &[
            "Guten Tag, kann ich Ihnen helfen?",
            "Haben Sie den Kassenbon noch dabei?",
            "Möchten Sie ein neues Gerät oder lieber Ihr Geld zurück?",
        ],
        yours: &[
            "Erkläre höflich, was passiert ist.",
            "Sag, wann du das Gerät gekauft hast.",
            "Sag, welche Lösung du bevorzugst, und begründe sie.",
        ],
        phrases: &[
            "Entschuldigen Sie bitte, ich habe ein Problem …",
            "Ich habe das Gerät am … gekauft.",
            "Funktioniert leider nicht mehr.",
            "Ich wäre froh über einen Umtausch, weil …",
        ],
        prep_secs: 25,
        speak_secs: 60,
    },
    SpeakingTask {
        tag: "Meinung",
        title: "Homeoffice oder Büro?",
        situation: "In deinem Team wird diskutiert, ob alle wieder täglich ins Büro kommen sollen. Äußere deine Meinung.",
        partner: &[
            "Ich finde, im Büro ist die Zusammenarbeit einfach besser. Was meinst du?",
            "Aber zu Hause kann man sich doch viel besser konzentrieren, oder?",
            "Was würdest du der Geschäftsführung vorschlagen?",
        ],
        yours: &[
            "Nimm klar Stellung und begründe sie.",
            "Gehe auf das Argument deines Partners ein.",
            "Mache einen konkreten Vorschlag für die Firma.",
        ],
        phrases: &[
            "Meiner Meinung nach …",
            "Da bin ich anderer Meinung, weil …",
            "Ich gebe dir teilweise recht, aber …",
            "Mein Vorschlag wäre …",
        ],
        prep_secs: 30,
        speak_secs: 75,
    },
    SpeakingTask {
        tag: "Gesundheit",
        title: "Beim Arzt",
        situation: "Du hast seit zwei Tagen Kopfschmerzen und Fieber. Beschreibe deine Beschwerden und frage nach Medikamenten.",
        partner: &[
            "Guten Tag, was führt Sie zu mir?",
            "Seit wann haben Sie die Schmerzen genau?",
            "Haben Sie schon etwas dagegen genommen?",
        ],
        yours: &[
            "Nenne deine Symptome und seit wann du sie hast.",
            "Erzähle, was du bereits versucht hast.",
            "Frage, was du tun solltest und ob du Medikamente bekommst.",
        ],
        phrases: &[
            "Ich habe seit zwei Tagen …",
            "Außerdem habe ich Fieber, ungefähr 38 Grad.",
            "Ich habe schon … genommen, aber es hilft nicht.",
            "Was würden Sie mir empfehlen?",
        ],
        prep_secs: 20,
        speak_secs: 50,
    },
    SpeakingTask {
        tag: "Smalltalk",
        title: "Urlaubspläne",
        situation: "Eine Kollegin fragt dich im Büro, was du in den Ferien machst.",
        partner: &[
            "Na, hast du schon Pläne für den Urlaub?",
            "Oh, das klingt schön. Warum gerade dorthin?",
            "Ich war letztes Jahr auch dort. Ich kann dir ein paar Tipps geben.",
        ],
        yours: &[
            "Nenne dein Reiseziel und die Dauer.",
            "Begründe deine Wahl mit zwei Details.",
            "Reagiere auf das Angebot und stelle eine Frage.",
        ],
        phrases: &[
            "Ich fahre im Juli für zwei Wochen nach …",
            "Ich habe mich dafür entschieden, weil …",
            "Das ist lieb, danke! Was würdest du empfehlen?",
            "Ich freue mich schon sehr darauf.",
        ],
        prep_secs: 20,
        speak_secs: 45,
    },
    SpeakingTask {
        tag: "Alltag",
        title: "Reklamation im Restaurant",
        situation: "Dein Essen ist kalt angekommen. Sprich die Bedienung höflich an und verlange eine Lösung.",
        partner: &[
            "Guten Abend, ist alles in Ordnung?",
            "Das tut mir leid. Möchten Sie etwas anderes?",
            "Ich könnte Ihnen einen neuen Teller bringen oder die Rechnung reduzieren.",
        ],
        yours: &[
            "Beschreibe höflich, was das Problem ist.",
            "Sag, was du erwartest, und begründe es kurz.",
            "Wähle eine Lösung und bedanke dich.",
        ],
        phrases: &[
            "Entschuldigen Sie bitte, aber …",
            "Das Essen ist leider schon kalt.",
            "Ich wäre Ihnen dankbar, wenn …",
            "Vielen Dank, das ist sehr freundlich.",
        ],
        prep_secs: 25,
        speak_secs: 60,
    },
];
