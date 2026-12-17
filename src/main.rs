use std::io;

#[derive(Clone, Copy)]
enum Napravlenie {
    Север,
    Восток,
    Юг,
    Запад,
}

const MAP: [[usize; 9]; 7] = [
    [0, 1, 0, 1, 0, 0, 0, 0, 0],
    [0, 1, 0, 0, 0, 1, 0, 1, 0],
    [0, 1, 1, 1, 0, 1, 0, 1, 0],
    [0, 0, 0, 0, 0, 1, 0, 1, 0],
    [0, 1, 0, 1, 1, 1, 0, 1, 0],
    [0, 1, 0, 0, 0, 0, 0, 1, 0],
    [0, 1, 1, 1, 1, 0, 1, 1, 0],
];

const TEMPLATES: [&str; 13] = [
    include_str!("../templates/A.txt"),
    include_str!("../templates/B.txt"),
    include_str!("../templates/C.txt"),
    include_str!("../templates/D.txt"),
    include_str!("../templates/E.txt"),
    include_str!("../templates/F.txt"),
    include_str!("../templates/G.txt"),
    include_str!("../templates/H.txt"),
    include_str!("../templates/I.txt"),
    include_str!("../templates/J.txt"),
    include_str!("../templates/K.txt"),
    include_str!("../templates/L.txt"),
    include_str!("../templates/M.txt"),
];

const DOOR_TEMPLATES: [[&str; 13]; 4] = [
    [
        include_str!("../dver/AN.txt"),
        include_str!("../dver/BN.txt"),
        include_str!("../dver/CN.txt"),
        include_str!("../dver/DN.txt"),
        include_str!("../dver/EN.txt"),
        include_str!("../dver/FN.txt"),
        include_str!("../dver/GN.txt"),
        include_str!("../dver/HN.txt"),
        include_str!("../dver/IN.txt"),
        include_str!("../dver/JN.txt"),
        include_str!("../dver/KN.txt"),
        include_str!("../dver/LN.txt"),
        include_str!("../dver/MN.txt")
    ],
    [
        include_str!("../dver/AE.txt"),
        include_str!("../dver/BE.txt"),
        include_str!("../dver/CE.txt"),
        include_str!("../dver/DE.txt"),
        include_str!("../dver/EE.txt"),
        include_str!("../dver/FE.txt"),
        include_str!("../dver/GE.txt"),
        include_str!("../dver/HE.txt"),
        include_str!("../dver/IE.txt"),
        include_str!("../dver/JE.txt"),
        include_str!("../dver/KE.txt"),
        include_str!("../dver/LE.txt"),
        include_str!("../dver/ME.txt")
    ],
    [
        include_str!("../dver/AS.txt"),
        include_str!("../dver/BS.txt"),
        include_str!("../dver/CS.txt"),
        include_str!("../dver/DS.txt"),
        include_str!("../dver/ES.txt"),
        include_str!("../dver/FS.txt"),
        include_str!("../dver/GS.txt"),
        include_str!("../dver/HS.txt"),
        include_str!("../dver/IS.txt"),
        include_str!("../dver/JS.txt"),
        include_str!("../dver/KS.txt"),
        include_str!("../dver/LS.txt"),
        include_str!("../dver/MS.txt")
    ],
    [
        include_str!("../dver/AW.txt"),
        include_str!("../dver/BW.txt"),
        include_str!("../dver/CW.txt"),
        include_str!("../dver/DW.txt"),
        include_str!("../dver/EW.txt"),
        include_str!("../dver/FW.txt"),
        include_str!("../dver/GW.txt"),
        include_str!("../dver/HW.txt"),
        include_str!("../dver/IW.txt"),
        include_str!("../dver/JW.txt"),
        include_str!("../dver/KW.txt"),
        include_str!("../dver/LW.txt"),
        include_str!("../dver/MW.txt")
    ],
];

const BLOCKS: [(isize, isize); 13] = [
    (-2, 3),
    (2, 3),
    (-1, 3),
    (1, 3),
    (0, 3),
    (-1, 2),
    (1, 2),
    (0, 2),
    (-1, 1),
    (1, 1),
    (0, 1),
    (-1, 0),
    (1, 0),
];

struct Person {
    y: usize,
    x: usize,
    dir: Napravlenie,
    key: bool,
    finished: bool,
}

impl Person {
    fn new() -> Self {
        Self {
            y: 0,
            x: 2,
            dir: Napravlenie::Север,
            key: false,
            finished: false,
        }
    }

    fn vpered(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(0, -1),
            Napravlenie::Юг => self.move_to(0, 1),
            Napravlenie::Восток => self.move_to(1, 0),
            Napravlenie::Запад => self.move_to(-1, 0),
        }
    }

    fn vlevo(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(-1, 0),
            Napravlenie::Юг => self.move_to(1, 0),
            Napravlenie::Восток => self.move_to(0, -1),
            Napravlenie::Запад => self.move_to(0, 1),
        }
    }

    fn nazad(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(0, 1),
            Napravlenie::Юг => self.move_to(0, -1),
            Napravlenie::Восток => self.move_to(-1, 0),
            Napravlenie::Запад => self.move_to(1, 0),
        }
    }

    fn vpravo(&mut self) {
        match self.dir {
            Napravlenie::Север => self.move_to(1, 0),
            Napravlenie::Юг => self.move_to(-1, 0),
            Napravlenie::Восток => self.move_to(0, 1),
            Napravlenie::Запад => self.move_to(0, -1),
        }
    }

    fn move_to(&mut self, dx: isize, dy: isize) {
        let x = self.x as isize + dx;
        let y = self.y as isize + dy;

        if x < 0 || x >= 9 || y < 0 || y >= 7 {
            println!("Нельзя выйти за границы карты");
            self.info();
            return;
        }

        if MAP[y as usize][x as usize] == 1 {
            println!("Здесь стена");
            self.info();
            return;
        }

        self.x = x as usize;
        self.y = y as usize;

        if self.y == 0 && self.x == 0 && !self.key {
            self.key = true;
            println!("Вы нашли сундук! Вы получили ключ!");
        }

        if self.y == 6 && self.x == 5 {
            if self.key {
                println!("Вы нашли выход!");
                println!("У вас есть ключ.");
                println!("Выход открыт!");
                self.finished = true;
                self.info();
                return;
            } else {
                println!("Вы нашли выход, но он закрыт. Сначала нужно найти ключ.");
            }
        }

        self.info();
    }

    fn povorot_levo(&mut self) {
        self.dir = match self.dir {
            Napravlenie::Север => Napravlenie::Запад,
            Napravlenie::Запад => Napravlenie::Юг,
            Napravlenie::Юг => Napravlenie::Восток,
            Napravlenie::Восток => Napravlenie::Север,
        };

        self.info();
    }

    fn povorot_pravo(&mut self) {
        self.dir = match self.dir {
            Napravlenie::Север => Napravlenie::Восток,
            Napravlenie::Восток => Napravlenie::Юг,
            Napravlenie::Юг => Napravlenie::Запад,
            Napravlenie::Запад => Napravlenie::Север,
        };

        self.info();
    }

    fn is_wall(x: isize, y: isize) -> bool {
        if x < 0 || x >= 9 || y < 0 || y >= 7 {
            return true;
        }

        MAP[y as usize][x as usize] == 1
    }

    fn world_at(&self, side: isize, forward: isize) -> (isize, isize) {
        let (fx, fy, rx, ry) = match self.dir {
            Napravlenie::Север => (0, -1, 1, 0),
            Napravlenie::Юг => (0, 1, -1, 0),
            Napravlenie::Восток => (1, 0, 0, 1),
            Napravlenie::Запад => (-1, 0, 0, -1),
        };

        (
            self.x as isize + fx * forward + rx * side,
            self.y as isize + fy * forward + ry * side,
        )
    }

    fn is_door(x: isize, y: isize) -> bool {
        x == 5 && y == 6
    }

    // FIXME index door template, must be dependes on user direction and door direction
    fn direction_index(&self) -> usize {
        match self.dir {
            Napravlenie::Север => 0,
            Napravlenie::Восток => 1,
            Napravlenie::Юг => 2,
            Napravlenie::Запад => 3,
        }
    }

    fn draw_template(result: &mut [Vec<char>], template_text: &str) {
        for (y, line) in template_text.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if ch == '`' {
                    continue;
                }
                if y < result.len() && x < result[y].len() {
                    result[y][x] = ch;
                }
            }
        }
    }

    fn pole_zreniya(&self) {
        let mut result: Vec<Vec<char>> = Vec::new();

        result.push("╔════════════════════════╗".chars().collect());

        for _ in 0..12 {
            let mut line: Vec<char> = "║".chars().collect();
            line.extend(std::iter::repeat('`').take(24));
            line.push('║');
            result.push(line);
        }

        result.push("╚════════════════════════╝".chars().collect());

        for (i, &(side, forward)) in BLOCKS.iter().enumerate() {
            let (x, y) = self.world_at(side, forward);

            if Self::is_door(x, y) {
                Self::draw_template(
                    &mut result,
                    DOOR_TEMPLATES[self.direction_index()][i],
                );
            } else if Self::is_wall(x, y) {
                Self::draw_template(&mut result, TEMPLATES[i]);
            }
        }

        // Показываем ключ прямо в перспективе, пока игрок его не подобрал.
        // Ключ лежит на клетке (0, 0), а его экранная позиция зависит
        // от направления взгляда и расстояния до него.
        if !self.key {
            for &(side, forward) in BLOCKS.iter() {
                let (x, y) = self.world_at(side, forward);
                if x == 0 && y == 0 {
                    let screen_x = (12 + side * 5) as usize;
                    let screen_y = (10 - forward * 2) as usize;
                    if screen_y < result.len() && screen_x + 1 < result[screen_y].len() - 1 {
                        result[screen_y][screen_x] = '🔑';
                        result[screen_y][screen_x + 1] = ' ';
                    }
                    break;
                }
            }
        }

        for line in result {
            println!("{}", line.iter().collect::<String>());
        }
    }

    fn info(&self) {
        let direction = match self.dir {
            Napravlenie::Север => "Север",
            Napravlenie::Юг => "Юг",
            Napravlenie::Восток => "Восток",
            Napravlenie::Запад => "Запад",
        };

        println!("Координаты: ({}, {})", self.y + 1, self.x + 1);
        println!("Направление: {}", direction);
        println!("Ключ: {}", if self.key { "🔑 найден" } else { "🔒 нет" });
        println!();

        self.pole_zreniya();

        println!();
    }
}

fn pokazat_konec() {
    println!();
    println!("╔══════════════════════════════════════╗");
    println!("║                                      ║");
    println!("║              КОНЕЦ ИГРЫ              ║");
    println!("║                                      ║");
    println!("║       Вы успешно нашли выход!        ║");
    println!("║                                      ║");
    println!("║       1 — Начать игру заново         ║");
    println!("║       2 — Выйти из игры              ║");
    println!("║                                      ║");
    println!("╚══════════════════════════════════════╝");
}

fn main() {
    let mut person = Person::new();

    person.info();

    loop {
        // После победы управление перемещением блокируется:
        // доступны только перезапуск или выход.
        if person.finished {
            pokazat_konec();

            loop {
                let mut choice = String::new();
                if io::stdin().read_line(&mut choice).is_err() {
                    println!("Не удалось прочитать выбор. Введите 1 или 2.");
                    continue;
                }

                match choice.trim() {
                    "1" | "заново" | "начать заново" => {
                        person = Person::new();
                        println!("Новая игра началась!");
                        person.info();
                        break;
                    }
                    "2" | "выйти" | "выход" => {
                        println!("Спасибо за игру!");
                        return;
                    }
                    _ => println!("Выберите 1 (начать заново) или 2 (выйти)."),
                }
            }
            continue;
        }

        let mut text = String::new();

        if io::stdin().read_line(&mut text).is_err() {
            println!("Не удалось прочитать команду.");
            continue;
        }

        match text.trim() {
            "w" => person.vpered(),
            "a" => person.vlevo(),
            "s" => person.nazad(),
            "d" => person.vpravo(),
            "q" => person.povorot_levo(),
            "e" => person.povorot_pravo(),

            "выйти" => {
                println!("Игра завершена.");
                break;
            }

            _ => {
                println!("Неверная команда.");
            }
        }
    }
}
