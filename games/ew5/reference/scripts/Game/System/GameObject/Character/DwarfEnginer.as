package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class DwarfEnginer extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function DwarfEnginer()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 48)
            {
               if(setHitTest(this,this.boxHit,3,1,"stun",0.5,2,0))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.pierceEffect(clip.x - 120,clip.y - 40,1,-1);
                  }
                  else
                  {
                     mGF.effectMgr.pierceEffect(clip.x + 120,clip.y - 40,1,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_arrow",0.6);
               }
            }
            if(this.currentFrame == 45)
            {
               mGF.soundMgr.playSoundEffect("se_shootgun",0.6);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

