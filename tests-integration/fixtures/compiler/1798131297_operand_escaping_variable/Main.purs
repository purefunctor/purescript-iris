module Main where

same :: forall a. a -> a -> Int
same _ _ = 1

useBoth :: (forall a b. a -> b -> Int) -> Int -> Int
useBoth function value = function value value

useNested :: (forall a. a -> (forall b. b -> Int)) -> Int -> Int
useNested function value = function value value

both z = (\_ y -> same y z) `useBoth` 1

nested z = (\_ y -> same y z) `useNested` 1
