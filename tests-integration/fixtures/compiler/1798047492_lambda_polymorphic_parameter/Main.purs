module Main where

data Box a = Box a

with :: forall a b. Box a -> (a -> b) -> b
with (Box a) f = f a

withIndex :: forall a b. Box a -> (Int -> a -> b) -> b
withIndex (Box a) f = f 0 a

same :: forall a. a -> a -> Int
same _ _ = 0

increment :: Int -> Int
increment x = x

useMonomorphic :: Box (Int -> Int) -> Int
useMonomorphic (Box f) = f 0

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity (Box f) = f 0

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

argument :: Box (forall a. a -> a) -> Int
argument box = with box (\f -> same f increment)

laterArgument :: Box (forall a. a -> a) -> Int
laterArgument box = withIndex box (\_ f -> same f increment)

constructor :: Box (forall a. a -> a) -> Int
constructor box = with box (\f -> useMonomorphic (Box f))

conditional :: Box (forall a. a -> a) -> Int
conditional box = with box (\f -> (if true then f else increment) 1)

local :: Box (forall a. a -> a) -> Int
local box = with box (\f -> let wrapped = Box f in useMonomorphic wrapped)

escaping :: Box (forall a. a -> a) -> Int
escaping box = with box (\f -> Box f # useIdentity)
