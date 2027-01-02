module Main where

type Handler = { run :: Int -> Int, other :: Int -> Int }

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
    (\flag -> (\run -> run value) (if flag then row.run else row.other)) true

section :: Int -> Boolean -> Handler -> Int
section n active row = select 7
  where
  select :: Int -> Int
  select = case { n }, _ of
    { n: 0 }, _ | active, active -> 1
    _, value -> (\run -> run value) row.run

discard :: Int -> Boolean -> Handler -> Int
discard n active row = case { n }, (do n) of
  { n: 0 }, _ | active, active -> 1
  { n: value }, _ -> (\run -> run value) row.run

accessor :: Int -> Boolean -> Handler -> Int
accessor n active row = case { n }, (_.n) of
  { n: 0 }, _ | active, active -> 1
  { n: value }, _ -> (\run -> run value) row.run

wildcard :: Int -> Boolean -> Handler -> Int
wildcard n active row = case row, { n } of
  _, { n: 0 } | active, active -> 1
  _, _ | true -> (\flag -> (\run -> run 7) (if flag then row.run else row.other)) true

fallback :: Int -> Boolean -> Handler -> Int
fallback n active row = case row, { n } of
  _, { n: 0 } | active, active -> 1
  _, record | (if true then true else false) ->
    (\flag -> (\run -> run 7) (if flag then row.run else row.other)) true
  _, _ -> 1000

computedGuard :: Int -> Boolean -> Handler -> Int
computedGuard n active row = case (do n), { n } of
  _, { n: 0 } | active, active -> 1
  _, record | (if true then true else false) ->
    (\run -> run record.n) (if true then row.run else row.other)
  _, _ -> 1000

nestedArgument :: Int -> Boolean -> Handler -> Int
nestedArgument n active row = case row, { n } of
  _, { n: 0 } | active, active -> 1
  _, record | (if true then true else false) ->
    (\run -> run record.n) (if true then (if true then row.run else row.other) else row.other)
  _, _ -> 1000

computedTest :: Handler -> Int
computedTest row =
  let
    flag = case true of
      value | value -> value
      _ -> false
  in
    if (case flag of
      true | true -> true
      _ -> false)
    then (\run -> run 7) (if flag then row.run else row.other)
    else 97

combinedTest :: Handler -> Int
combinedTest row =
  let
    flag = case (case true of
      true -> true
      _ -> false) of
      true | true -> true
      _ -> false
  in
    let
      result = case flag, row of
        value@true, _ | value -> value
        _, _ -> false
    in
      (\run -> run 7) row.run

selected :: Handler -> Int
selected row = (\run -> run 7) (if (if true then true else false) then row.run else row.other)

selectedLater :: Int -> Boolean -> Handler -> Int
selectedLater n active row = case row, { n } of
  _, { n: 0 } | active, active -> 1
  _, record | (if true then (if true then true else false) else false) ->
    (\run -> run record.n) (if (if true then true else false) then row.run else row.other)
  _, _ -> 1000

twoTests :: Int -> Handler -> Int
twoTests n row = case n of
  _ | (let x = true in x), (let y = true in y) ->
    (\run -> run 7) (if true then row.run else row.other)
  _ -> 98
