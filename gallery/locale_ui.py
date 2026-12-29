import tkinter as tk,ctypes,re
from engine import R
path=R/'language.txt'
mode=path.read_text().strip() if path.exists() else 'ru'
def set_lang(code):
 global mode
 path.write_text(code)
 mode=code
def english():return mode=='en' or (mode=='auto' and ctypes.windll.kernel32.GetUserDefaultUILanguage()&1023!=25)
pairs="""Мгновенный повтор|Instant Replay
Запись|Recording
Частота, FPS|Frame rate, FPS
Кодировщик|Encoder
Пресет|Preset
Режим|Mode
Битрейт|Bitrate
Мбит/с|Mbps
от 1 до 200|1 to 200
Автоматически по сцене. Для ручной настройки выбери CBR.|Automatic. Select CBR to set a fixed bitrate.
Для Discord и OBS. Действует со следующего открытия HUD.|Discord and OBS. Takes effect next time you open the HUD.
Выключен|Off
Изменять высоту голоса|Change voice pitch
Голос меняется в готовом файле. Discord без изменений.|Only saved clips are processed. Discord stays unchanged.
Высота голоса, полутоны|Pitch in semitones
Настройки|Settings
Качество записи|Video quality
Звук и микрофон|Audio and microphone
Питч голоса|Voice pitch
Длительность повтора|Replay duration
Память|Memory
Открыть панель|Open overlay
Сохранить повтор|Save replay
Запись • старт / стоп|Start or stop recording
Галерея|Gallery
Остановить захват и закрыть HUD|Stop capture and exit
Идёт запись|Recording
Не записывается|Not recording
Проверьте файл в галерее|Check the gallery
Применить|Apply
Настройки применены|Settings applied
Выкл|Off
Вкл|On
Повторы и записи|Replays and recordings
При переключении буфер начнёт заполняться заново.|Switching resets the replay buffer.
Показывать HUD при демонстрации экрана|Show HUD while sharing your screen
Язык интерфейса|Interface language
Микрофон|Microphone
Моно|Mono
Общий звук|System audio
Стерео|Stereo
Приглушение под голос|Voice ducking
Своё время|Custom
От 1 до 20 минут|1 to 20 minutes
мин|min
Питч|Pitch
Повтор сохранён|Replay saved
Сохраняю повтор…|Saving replay…
Запись сохранена|Recording saved
Запись началась|Recording started
Микрофон включён|Microphone on
Микрофон выключен|Microphone off
Снимок сохранён|Screenshot saved
Запуск повтора|Starting replay
Остановка повтора|Stopping replay
Включён|On
Меняется только микрофон. Общий звук остаётся прежним.|Only microphone audio is processed.
Пока питч выключен, обработка не запускается.|No processing while pitch is off.
Настройки сохранены|Settings saved
Без лимита памяти|No memory cap
Свободно|Free
ГБ|GB
Снимок|Screenshot
включён|on
выключен|off
Нет связи с OBS. Пробую подключиться заново.|Reconnecting to OBS…
Выше 180 FPS при захвате экрана возможны повторы кадров.|Display capture may repeat frames above 180 FPS.
Аппаратное кодирование NVIDIA|NVIDIA hardware encoding
Применение сбросит несохранённый повтор|Applying clears the replay buffer
Текущие параметры записи|Current recording settings
Авто|Auto
Введи число от 1 до 20|Enter a number from 1 to 20
Без лимита. Расход ОЗУ зависит от длительности и движения в кадре.|Uncapped. Memory use depends on duration and motion.
Включить|Enable
Выключить|Disable
Начать|Start
Остановить и сохранить|Stop and save
Сохранить|Save
Постоянный битрейт|Constant bitrate
дБ|dB
Выбрано|Selected
Повтор|Replay
Рабочий стол|Desktop
Все|All
Папка Replay|Replay folder
ИГРЫ И ПРИЛОЖЕНИЯ|GAMES AND APPS
Сначала новые|Newest first
Показать в папке|Show in folder
Пауза|Pause
Обрезать|Trim
Внешний плеер|Open in VLC
Файл перемещён или удалён|File moved or deleted
Отмена|Cancel
Сохранить копию|Save a copy
Все приложения|All apps
Копия сохраняется|Saving copy
Дождись завершения обрезки|Wait for export
Видео ещё не готово|Video not ready
Попробуй после начала воспроизведения|Wait for playback to begin
Начало|Start
Конец|End
Повторить|Replay
Здесь пока нет файлов|No clips yet
из|of
Не удалось открыть видео|Cannot play video
Попробовать снова|Retry
Не удалось открыть файл|Cannot open file
Свернуть|Minimize
Продолжить|Resume
Все файлы|All files
Повторы|Replays
Записи|Recordings
Снимки|Screenshots
Фрагмент|Selection
Сохранение|Saving
0,1 с|0.1 s
Скорость|Speed
Баланс|Balanced
Игровой|Gaming
Качество|Quality
Битрейт подстраивается под сцену|Adaptive bitrate
Обработка голоса|Processing voice
Клип появится в галерее после обработки|Clip will appear in the gallery
Запись с питчем сохранена|Pitched recording saved
Повтор с питчем сохранён|Pitched replay saved
Запись остановлена|Recording stopped
Сохранение файла|Saving file
Копия сохранена|Copy saved
Ошибка Blur|Blur failed
Исходный файл сохранён|Original file kept
Дождись завершения обработки|Wait for export
Ошибка обработки голоса|Pitch failed
Исходный голос в файле. Проверь папку|Original voice in file. Check folder.
Сначала заверши запись|Stop recording first
Запуск записи|Starting recording
Проверь OBS|Check OBS
Запись не подтверждена|Recording not confirmed
Выбери профиль ReplayHUD в OBS|Select a ReplayHUD profile in OBS
Открываю Eclipse…|Opening Eclipse…
Повтор ещё сохраняется|Replay is being saved
Сначала включите мгновенный повтор|Enable Instant Replay first
Дождись сохранения повтора|Wait for replay to save
Дождись сохранения копии|Wait for export
Сначала завершите запись|Stop recording first
Введи битрейт от 1 до 200 Мбит/с|Enter 1 to 200 Mbps
Выбери сдвиг высоты или эффект|Select a nonzero pitch
Без лимита. Примерно|Uncapped. About
при выбранном битрейте|at this bitrate
минута|min
минуты|min
минут|min
сек|sec
янв|Jan
фев|Feb
мар|Mar
апр|Apr
май|May
июн|Jun
июл|Jul
авг|Aug
сен|Sep
окт|Oct
ноя|Nov
дек|Dec"""
table=dict(x.split('|') for x in pairs.splitlines())
pattern=re.compile(r'(?<!\w)(?:'+'|'.join(map(re.escape,sorted(table,key=len,reverse=True)))+r')(?!\w)')
def L(s):
 if not isinstance(s,str) or not english():return s
 return pattern.sub(lambda m:table[m[0]],s)
original=tk.Misc._options
def translated(self,cnf,kw=None):
 args=original(self,cnf,kw)
 if '-text' in args:
  i=args.index('-text')+1
  if i<len(args):return args[:i]+(L(args[i]),)+args[i+1:]
 return args
tk.Misc._options=translated
