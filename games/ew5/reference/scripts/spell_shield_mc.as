package
{
   import Game.System.GameObject.Spell.SpellShield;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4828")]
   public dynamic class spell_shield_mc extends SpellShield
   {
      
      public function spell_shield_mc()
      {
         super();
         addFrameScript(60,this.frame61);
      }
      
      internal function frame61() : *
      {
         stop();
      }
   }
}

