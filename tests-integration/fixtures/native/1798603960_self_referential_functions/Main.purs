module Main where

import Prelude

import Control.Lazy (class Lazy, defer, fix)
import Data.Maybe (Maybe(..))
import Data.String.CodeUnits as CodeUnits
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Console (logShow)

newtype Parser a = Parser (Int -> String -> Maybe (Tuple a Int))

instance Lazy (Parser a) where
  defer thunk = Parser \position input -> run (thunk unit) position input

run :: forall a. Parser a -> Int -> String -> Maybe (Tuple a Int)
run (Parser parser) = parser

andThen :: forall a b. Parser a -> (a -> Parser b) -> Parser b
andThen parser next = Parser \position input -> case run parser position input of
  Nothing -> Nothing
  Just (Tuple value rest) -> run (next value) rest input

orElse :: forall a. Parser a -> Parser a -> Parser a
orElse left right = Parser \position input -> case run left position input of
  Nothing -> run right position input
  result -> result

succeed :: forall a. a -> Parser a
succeed value = Parser \position _ -> Just (Tuple value position)

character :: Char -> Parser Unit
character expected = Parser \position input -> case CodeUnits.charAt position input of
  Just found | found == expected -> Just (Tuple unit (position + 1))
  _ -> Nothing

nesting :: Parser Int
nesting = fix \self ->
  orElse
    (character '(' `andThen` \_ -> self `andThen` \depth -> character ')' `andThen` \_ -> succeed (depth + 1))
    (succeed 0)

counted :: Int -> Parser Int
counted weight = go
  where
  go = defer \_ -> orElse (character '*' `andThen` \_ -> map' (_ + weight) go) (succeed 0)
  map' function parser = parser `andThen` \value -> succeed (function value)

alternating :: Boolean -> Parser Int
alternating first = if first then left else right
  where
  left = defer \_ -> orElse (character 'a' `andThen` \_ -> right `andThen` \count -> succeed (count + 1)) (succeed 0)
  right = defer \_ -> orElse (character 'b' `andThen` \_ -> left `andThen` \count -> succeed (count + 10)) (succeed 0)

factorial :: Int -> Int
factorial = fix \self value -> if value == 0 then 1 else value * self (value - 1)

type Parity = { even :: Int -> Boolean, odd :: Int -> Boolean }

parity :: Boolean -> Parity
parity zero = operations
  where
  operations =
    { even: \value -> if value == 0 then zero else operations.odd (value - 1)
    , odd: \value -> if value == 0 then not zero else operations.even (value - 1)
    }

result :: forall a. Maybe (Tuple a Int) -> Maybe a
result = map \(Tuple value _) -> value

main :: Effect Unit
main = do
  logShow (factorial 10)
  logShow (result (run nesting 0 "((()))"))
  logShow (result (run nesting 0 "((())"))
  logShow (result (run (counted 3) 0 "****"))
  logShow (result (run (alternating true) 0 "ababa"))
  logShow (result (run (alternating false) 0 "baba"))
  logShow ((parity true).even 11)
  logShow ((parity false).odd 11)
