module Library (capture, keep, twice) where

foreign import observe :: Int -> Int

capture :: Int -> Int -> Int
capture n = keep (observe n)

keep :: forall a b. a -> b -> a
keep a _ = a

twice :: forall a. a -> Array a
twice a = [ a, a ]
