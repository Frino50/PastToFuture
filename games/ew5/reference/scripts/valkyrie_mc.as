package
{
   import Game.System.GameObject.Character.Valkyrie;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol661")]
   public dynamic class valkyrie_mc extends Valkyrie
   {
      
      public function valkyrie_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,121,this.frame122,141,this.frame142,151,this.frame152,161,this.frame162,182,this.frame183,237,this.frame238);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame122() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame142() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame152() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame162() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame183() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame238() : *
      {
         stop();
      }
   }
}

