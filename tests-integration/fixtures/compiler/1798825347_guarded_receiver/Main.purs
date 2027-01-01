module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))
import Partial.Unsafe (unsafePartial)

type Row = { run :: Int -> Int, other :: Int -> Int }

literal :: Row -> Int
literal row = (case row of target | true -> target.run) 7

substituted :: Row -> Int
substituted row =
  (\b -> (case row of
    target | b -> target.run
    _ -> row.other) 7) true

scrutinee :: Row -> Int
scrutinee row =
  (\b -> (case b of
    true -> row.run
    false -> row.other) 7) true

fallback :: Row -> Int
fallback row = (if false then row.other else row.run) 7

folded :: Row -> Int
folded row =
  (case row of
    target | not false -> target.run
    _ -> row.other) 7

selected :: Row -> Int
selected row =
  (\b -> (case Just row of
    Just target | b -> target.run
    _ -> row.other) 7) true

later :: Row -> Int
later row =
  (\b c -> (case Just row of
    Just target | b -> target.run
    Just target | c -> target.other
    _ -> row.run) 7) false true

matched :: Row -> Int
matched row =
  (case 1 of
    1 -> row.run
    _ -> row.other) 7

nested :: Boolean -> Row -> Int
nested b row =
  let run = row.run
  in case { inner: { call: run } } of
    { inner: target } | b -> target.call 7
    _ -> run 7

named :: Row -> Int
named row = choose true
  where
  choose b = (if b then row.run else row.other) 7

curried :: Row -> Int
curried row = (\_ b -> (if b then row.run else row.other) 7) unit true

passed :: Row -> Int
passed row = (\k -> k true) (\b -> (if b then row.run else row.other) 7)

unpacked :: Row -> Int
unpacked row =
  (\b -> case Just b of
    Just c -> (if c then row.run else row.other) 7
    Nothing -> 0) true

projected :: Row -> Int
projected row =
  (\b -> let flags = { b } in (if flags.b then row.run else row.other) 7) true

aliased :: Row -> Int
aliased row =
  (\b -> let c = b in (if c then row.run else row.other) 7) true

shadowed :: Row -> Int
shadowed row =
  (\b -> (\b -> (if b then row.run else row.other) 7) b) true

bound :: Row -> Int
bound row =
  (\b@_ -> case b of c -> (if c then row.run else row.other) 7) true

destructured :: Row -> Int
destructured row =
  (case Just row of
    Just target -> \b -> (if b then target.run else target.other) 7
    Nothing -> \_ -> 0) true

multiple :: Row -> Int
multiple row =
  (\b -> case b, row of
    false, _ -> 0
    c, target -> (if c then target.run else target.other) 7) true

guardAlias :: Row -> Int
guardAlias row =
  (\b -> (case b of
    c | c -> row.run
    _ -> row.other) 7) true

localMethod :: Row -> Int
localMethod row =
  (\b -> let run = if b then row.run else row.other in run 7) true

passedMethod :: Row -> Int
passedMethod row =
  (\b -> (\run -> run 7) (if b then row.run else row.other)) true

literalArgument :: Row -> Int
literalArgument row =
  (\b -> (if b then row.run else row.other) 7) (if true then true else false)

namedLiteral :: Row -> Int
namedLiteral row =
  (\b -> (case b, row of
    flag@false, _ -> row.other
    _, target -> target.run) 7) true

curriedMethod :: Row -> Int
curriedMethod row =
  (\b -> (\run x -> run x) (if b then row.run else row.other) 7) true

nestedMethod :: Row -> Int
nestedMethod row =
  (\b -> 1 + (\run -> run 7) (if b then row.run else row.other)) true

branchMethod :: Boolean -> Row -> Int
branchMethod flag row =
  (\b -> if flag then (\run -> run 7) (if b then row.run else row.other)
    else (\run -> run 8) (if b then row.run else row.other)) true

caseMethod :: Maybe Int -> Row -> Int
caseMethod input row =
  (\b -> case input of
    Just x -> (\run -> run x) (if b then row.run else row.other)
    _ -> (\run -> run 8) (if b then row.run else row.other)) true

aliasMethod :: Row -> Int
aliasMethod row =
  (\b -> let c = b in (\run -> run 7) (if c then row.run else row.other)) true

strictMethod :: (Int -> Int) -> Row -> Int
strictMethod f row =
  (\b -> let x = f 7 in (\run -> run x) (if b then row.run else row.other)) true

productMethod :: (Int -> Int) -> Row -> Int
productMethod f row =
  (\b -> case Tuple (f 7) 0 of
    Tuple x _ -> (\run -> run x) (if b then row.run else row.other)) true

guardMethod :: (Int -> Int) -> Row -> Int
guardMethod f row =
  (\b -> case 7 of
    x | y <- f x -> (\run -> run y) (if b then row.run else row.other)) true

helperMethod :: Row -> Int
helperMethod row =
  (\b -> let next x = x + 1 in (\run -> run (next 7)) (if b then row.run else row.other)) true

negativeMethod :: Row -> Int
negativeMethod row =
  (\b -> let x = -7 in (\run -> run x) (if b then row.run else row.other)) true

directMethod :: (Int -> Int) -> Row -> Int
directMethod f row = let x = f 7 in (\run -> run x) row.run

projectedMethod :: { x :: Int } -> Row -> Int
projectedMethod input row =
  (\b -> let x = input.x in (\run -> run x) (if b then row.run else row.other)) true

innerMethod :: Boolean -> Row -> Int
innerMethod flag row =
  (\b -> 1 + (if flag then (\run -> run 7) (if b then row.run else row.other) else 0)) true

constantMethod :: Row -> Int
constantMethod row =
  (\b -> 1 + (if b then (\run -> run 7) (if b then row.run else row.other) else 0)) true

flipped :: (Int -> Int) -> Row -> Int
flipped f row = row.run # \run -> run (f 7)

indirect :: Row -> Int
indirect row = let call run = run 7 in call row.run

dictionaryMethod :: Row -> Int
dictionaryMethod row = let n = zero :: Int in (\run -> run (n + 7)) row.run

newtype Box = Box Int

constructorMethod :: Row -> Int
constructorMethod row =
  let wrap = Box in (\run -> case wrap 7 of Box n -> run n) row.run

partialMethod :: Row -> Int
partialMethod row = unsafePartial (let n = unsafePartial 7 in (\run -> run n) row.run)

foldedMethod :: Row -> Int
foldedMethod row =
  let n = if true then 7 else 8 in (\run -> run n) row.run

letArgument :: Row -> Int
letArgument row =
  (\b -> 1 + (if b then (\run -> run 7) (let r = row in r.run) else 0)) true

constantGuard :: Row -> Int
constantGuard row =
  (\b -> 1 + (case 7 of
    x | b -> (\run -> run x) (if b then row.run else row.other)
    _ -> 0)) true

constantCase :: Row -> Int
constantCase row =
  (\b -> 1 + (case b of
    true -> (\run -> run 7) (if b then row.run else row.other)
    false -> 0)) true

falseBinding :: Row -> Int
falseBinding row =
  let n = if false then 8 else 7 in (\run -> run n) row.run

guardFallback :: Int -> Row -> Int
guardFallback i row =
  (\flag -> case i of
    _ | flag, n <- 7, otherwise -> (\run -> run n) row.run
    _ -> 0) true

guardBranch :: Boolean -> Row -> Int
guardBranch flag row = case flag of
  _ | n <- 7, flag -> (\run -> run n) row.run
  _ -> 0

testedGuard :: Int -> Row -> Int
testedGuard i row = case i of
  0 | n <- 7 -> (\run -> run n) row.run
    | otherwise -> 0
  _ -> 0

laterGuard :: Int -> Boolean -> Row -> Int
laterGuard i flag row = case i of
  0 | flag -> 1
    | n <- 7, otherwise -> (\run -> run n) row.run
  _ -> 0

afterGuard :: Int -> Boolean -> Row -> Int
afterGuard i flag row =
  (\b -> case flag, b of
    true, _ | n <- i, n == 9 -> 0
    _, true -> (\run -> run 7) (if true then row.run else row.other)
    _, _ -> 1) true

falseArgument :: Row -> Int
falseArgument row = (\run -> run 7) (if false then row.other else row.run)

foldedGuard :: Row -> Int
foldedGuard row =
  (\b -> case b of
    true | n <- 7 -> (\run -> run n) row.run
    _ -> 0) true

consecutiveGuards :: Row -> Int
consecutiveGuards row =
  (\b -> case 1 of
    _ | b, b, n <- 7 -> (\run -> run n) row.run
    _ -> 0) true

patternFallback :: Int -> Boolean -> Row -> Int
patternFallback i active row = case i of
  0 | n <- i, active -> n
  _ -> (\run -> run 7) row.run

booleanFallback :: Int -> Boolean -> Boolean -> Row -> Int
booleanFallback i a b row = case i of
  0 | a, b -> 1
  _ -> (\run -> run 7) row.run

interveningGuard :: Int -> Boolean -> Boolean -> Row -> Int
interveningGuard i a b row = case i of
  0 | n <- i, a -> n
    | b -> 1
  _ -> (\run -> run 7) row.run

operandMethod :: Row -> Int
operandMethod row = 1 + ((\b -> (\run -> run 7) (if b then row.run else row.other)) true)

tupleFallback :: Int -> Boolean -> Row -> Int
tupleFallback i active row = case Tuple i 7 of
  Tuple 0 _ | active, active -> 1
  Tuple _ n -> (\run -> run n) row.run

recordFallback :: (Int -> Int) -> Boolean -> Row -> Int
recordFallback f active row = case { n: f 7 } of
  { n: 0 } | active, active -> 1
  { n } -> (\run -> run n) row.run

afterStatement :: Int -> Row -> Int
afterStatement i row = case i of
  0 -> 1
  _ -> (\b -> (if b then row.run else row.other) 7) true

caseArgument :: Row -> Int
caseArgument row =
  (\b -> (\run -> run 7) (case b of
    true -> row.run
    _ -> row.other)) true
