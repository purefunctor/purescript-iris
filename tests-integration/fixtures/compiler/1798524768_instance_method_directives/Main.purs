-- @inline Library.combineInt.combine always
-- @inline export functorReader.map arity=2
-- @inline export chainReader.next arity=2
module Main where

import Prelude

import Data.Either (Either(..), either)
import Data.Function (flip)
import Data.Function.Uncurried (Fn2)
import Data.Tuple (Tuple(..), uncurry)
import Library (class Combine, Box, Count, Keep, Wrapped, combine, duplicate, invoke)

direct :: Int -> Int -> Int
direct x y = combine x y

applied :: Box Int -> Box Int -> Box Int
applied x y = combine x y

derived :: Wrapped -> Wrapped -> Wrapped
derived x y = combine x y

shared :: Box Int -> Box Int
shared x = duplicate x

overridden :: Wrapped -> Wrapped
overridden x = duplicate x

partial :: Box Int -> Box Int -> Box Int
partial x = combine x

staged :: forall a. Combine a => a -> a -> a
staged x y = let f = combine x in f y

throughPartial :: Box Int -> Box Int -> Box Int
throughPartial x y = staged x y

forwarded :: Count -> Count -> Count
forwarded x y = combine x y

kept :: Keep -> Keep -> Keep
kept x y = staged x y

withEmpty :: forall a. Monoid a => a -> a
withEmpty x = x <> mempty

emptyMember :: Count -> Count
emptyMember x = withEmpty x

callback :: Count -> { f :: Fn2 Int Int Int } -> Int
callback x r = invoke x r.f

selected :: Count -> { f :: Fn2 Int Int Int } -> Int
selected x r = invoke x (r # _.f)

newtype Handler = Handler { f :: Fn2 Int Int Int }

class Select a where
  select :: a -> Fn2 Int Int Int

instance selectHandler :: Select Handler where
  select (Handler r) = r.f

fromMember :: Count -> Handler -> Int
fromMember x r = invoke x (select r)

method :: { has :: String -> Boolean } -> Boolean
method r = r.has "a"

immediate :: { has :: String -> Boolean } -> Boolean
immediate r = (\h -> h "a") r.has

composed :: { has :: String -> Boolean } -> (String -> String) -> String -> Boolean
composed r f x = (r.has <<< f) x

nested :: { has :: String -> Boolean } -> Boolean
nested r = (\x -> (\h -> h x) r.has) "a"

chosen :: { has :: String -> Boolean } -> { has :: String -> Boolean } -> Boolean
chosen r s = (if false then s.has else r.has) "a"

newtype Store = Store { has :: String -> Boolean }

unwrapped :: Store -> String -> Boolean
unwrapped store key = has key
  where
  has = case store of Store s -> s.has

matched :: Store -> String -> Boolean
matched store key = (let Store s = store in s.has) key

flipped :: { f :: Int -> Int -> Int } -> Int
flipped r = flip r.f 1 2

uncurried :: { f :: Int -> Int -> Int } -> Int
uncurried r = uncurry r.f (Tuple 1 2)

newtype Reader a = Reader (Int -> a)

run :: forall a. Reader a -> Int -> a
run (Reader f) s = f s

chain :: forall a b. Reader a -> (a -> Reader b) -> Reader b
chain m k = Reader \s -> run (k (run m s)) s

instance functorReader :: Functor Reader where
  map f (Reader g) = Reader \s -> f (g s)

class Chain m where
  next :: forall a b. m a -> (a -> m b) -> m b

instance chainReader :: Chain Reader where
  next (Reader g) k = Reader \s -> case k (g s) of
    Reader h -> h s

repeated :: { f :: Int -> Int } -> Int -> Int
repeated r n = run (next (map r.f (Reader \s -> s)) \a -> map r.f (Reader \_ -> a)) n

throughEither :: { has :: Int -> Boolean } -> (Int -> Int) -> Boolean -> Boolean
throughEither r t b =
  either (const false) (r.has <<< (if b then t else identity)) (Right 3 :: Either Int Int)
