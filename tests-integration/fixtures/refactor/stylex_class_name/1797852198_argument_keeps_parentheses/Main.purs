module Main where

import Iris.StyleX as StyleX

styles = StyleX.create { root: { color: "red" } }

prefixed :: String -> String -> String
prefixed prefix _ = prefix

infixr 5 prefixed as <>

argument :: String
argument = prefixed "card " (StyleX.props styles.root).className

operand :: String
operand = "card " <> (StyleX.props styles.root).className
