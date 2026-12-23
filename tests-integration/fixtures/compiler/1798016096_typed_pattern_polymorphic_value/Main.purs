module Main where

type Identity = forall a. a -> a

identity :: forall a. a -> a
identity value = value

equation :: Identity -> String
equation (function :: Identity) = function "text"

lambda :: Identity -> String
lambda = \(function :: forall a. a -> a) -> function "text"

letPattern :: String
letPattern =
  let (function :: Identity) = identity
  in function "text"

casePattern :: String
casePattern = case identity of
  (function :: Identity) -> function "text"

guardPattern :: String
guardPattern
  | (function :: Identity) <- identity = function "text"
