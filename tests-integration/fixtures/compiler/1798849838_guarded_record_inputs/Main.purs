module Main where

type Handler = { run :: Int -> Int }

fields :: Int -> Boolean -> Handler -> Int
fields n active row = case active, { n } of
  _, { n: 0 } | active, active -> 1
  _, { n: value } -> (\run -> run value) row.run

whole :: Int -> Boolean -> Handler -> Int
whole n active row = case { n }, active of
  { n: 0 }, _ | active, active -> 1
  record, _ -> (\run -> run record.n) row.run

otherInput :: Int -> Boolean -> Handler -> Int
otherInput n active row = case { n }, n of
  { n: 0 }, _ | active, active -> 1
  _, value -> (\run -> run value) row.run

computed :: Int -> (Int -> Boolean) -> Handler -> Int
computed n test row = case { n }, test n of
  { n: 0 }, flag | flag, flag -> 1
  { n: value }, _ -> (\run -> run value) row.run

newtype Wrapped = Wrapped Int

erased :: Int -> Boolean -> Handler -> Int
erased n active row = case { n }, Wrapped n of
  { n: 0 }, _ | active, active -> 1
  _, Wrapped value -> (\run -> run value) row.run

guarded :: Int -> Boolean -> Handler -> Int
guarded n active row = case { n }, active of
  { n: 0 }, _ | active, active -> 1
  { n: value }, _ | true ->
    (\flag -> (\run -> run value) (if flag then row.run else row.run)) true
