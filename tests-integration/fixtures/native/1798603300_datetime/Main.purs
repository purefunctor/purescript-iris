module Main where

import Prelude

import Data.Date (Date, canonicalDate, diff, exactDate, isLeapYear, lastDayOfMonth, weekday)
import Data.DateTime (DateTime(..), adjust, date, time)
import Data.DateTime as DateTime
import Data.DateTime.Instant (fromDateTime, instant, toDateTime, unInstant)
import Data.Enum (toEnum)
import Data.Maybe (Maybe(..), fromJust)
import Data.Time (Time(..))
import Data.Time.Duration (Days(..), Hours(..), Milliseconds(..), Minutes(..))
import Data.Traversable (traverse)
import Effect (Effect)
import Effect.Console (log)
import Partial.Unsafe (unsafePartial)

mkDate :: Int -> Int -> Int -> Date
mkDate y m d = unsafePartial (fromJust (canonicalDate <$> toEnum y <*> toEnum m <*> toEnum d))

mkTime :: Int -> Int -> Int -> Int -> Time
mkTime h m s ms = unsafePartial (fromJust (Time <$> toEnum h <*> toEnum m <*> toEnum s <*> toEnum ms))

main :: Effect Unit
main = do
  let dates = [ mkDate 2024 2 29, mkDate 2023 2 29, mkDate 2000 12 31, mkDate 1970 1 1, mkDate 1969 12 31, mkDate 50 3 1, mkDate 99 12 31, mkDate (-44) 3 15, mkDate 1 1 1 ]
  log (show dates)
  log (show (map weekday dates))
  log (show (map (\d -> diff d (mkDate 1970 1 1) :: Days) dates))
  log (show (map (\d -> diff (mkDate 2000 1 1) d :: Milliseconds) dates))
  log (show (exactDate <$> toEnum 2023 <*> toEnum 2 <*> toEnum 29))
  log (show (map isLeapYear (unsafePartial (fromJust (traverse toEnum [ 1900, 2000, 2024, 2023 ])))))
  log (show (lastDayOfMonth <$> toEnum 2024 <*> toEnum 2))

  let moment = DateTime (mkDate 2024 12 31) (mkTime 23 59 58 999)
  log (show moment)
  log (show (adjust (Hours 1.0) moment))
  log (show (adjust (Minutes (-1500.0)) moment))
  log (show (adjust (Days 1.0e9) moment))
  log (show (adjust (Milliseconds 1.0) (DateTime (mkDate 75 6 15) (mkTime 0 0 0 0))))
  log (show (DateTime.diff moment (DateTime (mkDate 1970 1 1) (mkTime 0 0 0 0)) :: Milliseconds))

  let stamp = fromDateTime moment
  log (show (unInstant stamp))
  log (show (toDateTime stamp))
  log (show (map toDateTime (instant (Milliseconds (-1.0)))))
  log (show (map toDateTime (instant (Milliseconds (-62135596800001.0)))))
  log (show (map (date <<< toDateTime) (instant (Milliseconds 8.64e15))))
  log (show (map (time <<< toDateTime) (instant (Milliseconds 1234567890123.0))))
  log (show (instant (Milliseconds 8.7e15)))
  let at ms = unsafePartial (fromJust (toDateTime <$> instant (Milliseconds ms)))
  log (show (at (-1.5)))
  log (show (at (-0.25)))
  log (show (adjust (Milliseconds 0.5) (at (-1.0))))
  log (show (adjust (Milliseconds (-0.5)) (at 0.0)))
  log (show (unInstant (fromDateTime (at (-1.5)))))
