package
{
   import Game.System.GameObject.Character.Vampire;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol481")]
   public dynamic class vampire_mc extends Vampire
   {
      
      public function vampire_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,119,this.frame120,139,this.frame140,150,this.frame151,160,this.frame161,179,this.frame180,234,this.frame235);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame120() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame140() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame151() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame161() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame180() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame235() : *
      {
         stop();
      }
   }
}

