module Main where

import Prelude

import Control.Lazy (fix)
import Data.Array as Array
import Data.Either (either)
import Data.Lazy as DataLazy
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Exception (message, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

data Stream a = End | Stream a (DataLazy.Lazy (Stream a))

take :: forall a. Int -> Stream a -> Array a
take count stream = go count stream []
  where
  go 0 _ taken = taken
  go _ End taken = taken
  go remaining (Stream head tail) taken = go (remaining - 1) (DataLazy.force tail) (Array.snoc taken head)

sums :: Int -> Stream Int -> Stream Int -> Stream Int
sums limit (Stream left lefts) (Stream right rights)
  | left + right <= limit =
      Stream (left + right) (DataLazy.defer \_ -> sums limit (DataLazy.force lefts) (DataLazy.force rights))
sums _ _ _ = End

fibonacci :: Int -> Stream Int
fibonacci limit = numbers
  where
  numbers = Stream 0 (DataLazy.defer \_ -> Stream 1 (DataLazy.defer \_ -> sums limit numbers (tail numbers)))
  tail End = End
  tail (Stream _ rest) = DataLazy.force rest

countdown :: Int -> Stream Int
countdown limit = first
  where
  first = let start = limit in follow start
  follow value = if value == 0 then last else Stream value (DataLazy.defer \_ -> follow (value - 1))
  last = Stream 0 (DataLazy.defer \_ -> Stream (length first) (DataLazy.defer \_ -> End))
  length End = 0
  length (Stream value _) = value

premature :: Int -> Stream Int
premature start = stream
  where
  stream = (\offset -> Stream (offset + second stream) (DataLazy.defer \_ -> stream)) start
  second End = 0
  second (Stream value _) = value

ticker :: Ref.Ref Int -> Int -> Effect Unit
ticker counter limit = tick
  where
  tick = do
    count <- Ref.modify (_ + 1) counter
    when (count < limit) tick

main :: Effect Unit
main = do
  logShow (take 20 (fibonacci 1000))
  logShow (take 9 (countdown 3))
  let shared = fix \self -> DataLazy.defer \_ -> let _ = unsafePerformEffect (log "forced") in Array.length [ self ]
  logShow (DataLazy.force shared + DataLazy.force shared)
  outcome <- try (pure unit >>= \_ -> logShow (take 1 (premature 1)))
  log (either message (const "initialized") outcome)
  counter <- Ref.new 0
  ticker counter 1000
  Ref.read counter >>= logShow
