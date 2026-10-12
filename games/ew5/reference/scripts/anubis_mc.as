package
{
   import Game.System.GameObject.Character.Anubis;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1035")]
   public dynamic class anubis_mc extends Anubis
   {
      
      public function anubis_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,96,this.frame97,116,this.frame117,127,this.frame128,137,this.frame138,156,this.frame157,211,this.frame212);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame97() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame117() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame128() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame138() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame157() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame212() : *
      {
         stop();
      }
   }
}

