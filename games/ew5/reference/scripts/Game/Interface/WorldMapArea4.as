package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class WorldMapArea4 extends MovieClip
   {
      
      public var btn_playmore:SimpleButton;
      
      public var extra1:MovieClip;
      
      public var trial1:MovieClip;
      
      public var extra2:MovieClip;
      
      public var btn_option:SimpleButton;
      
      public var level1:MovieClip;
      
      public var trial2:MovieClip;
      
      public var level2:MovieClip;
      
      public var btn_back:SimpleButton;
      
      public var level3:MovieClip;
      
      public var btn_credit:SimpleButton;
      
      public var btn_achievement:SimpleButton;
      
      public var btn_formation:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var confirmBattle:*;
      
      private var stageID:int = 0;
      
      public function WorldMapArea4()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_formation.addEventListener(MouseEvent.CLICK,this.formationClick,false,0,true);
         this.btn_achievement.addEventListener(MouseEvent.CLICK,this.achievementClick,false,0,true);
         this.btn_credit.addEventListener(MouseEvent.CLICK,this.creditClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_option.addEventListener(MouseEvent.CLICK,this.optionClick,false,0,true);
         this.btn_back.addEventListener(MouseEvent.CLICK,this.backClick,false,0,true);
         this.level1.addEventListener(MouseEvent.CLICK,this.level1Click,false,0,true);
         this.level2.addEventListener(MouseEvent.CLICK,this.level2Click,false,0,true);
         this.level3.addEventListener(MouseEvent.CLICK,this.level3Click,false,0,true);
         this.extra1.addEventListener(MouseEvent.CLICK,this.extra1Click,false,0,true);
         this.extra2.addEventListener(MouseEvent.CLICK,this.extra2Click,false,0,true);
         this.trial1.addEventListener(MouseEvent.CLICK,this.trial1Click,false,0,true);
         this.trial2.addEventListener(MouseEvent.CLICK,this.trial2Click,false,0,true);
         this.level1.buttonMode = true;
         this.level2.buttonMode = true;
         this.level3.buttonMode = true;
         this.extra1.buttonMode = true;
         this.extra2.buttonMode = true;
         this.trial1.buttonMode = true;
         this.trial2.buttonMode = true;
         this.level1.visible = false;
         this.level2.visible = false;
         this.level3.visible = false;
         this.extra1.visible = false;
         this.extra2.visible = false;
         this.trial1.visible = false;
         this.trial2.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",9) >= 1)
         {
            this.level1.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",10) >= 1)
         {
            this.level2.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",11) >= 1)
         {
            this.level3.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra1.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra2.visible = true;
         }
         if(this.mGF.datMgr.getStageExtraClear() >= 8)
         {
            this.trial1.visible = true;
         }
         if(this.mGF.datMgr.getStageExtraClear() >= 8)
         {
            this.trial2.visible = true;
         }
         this.level1.clear.visible = false;
         this.level2.clear.visible = false;
         this.level3.clear.visible = false;
         this.extra1.clear.visible = false;
         this.extra2.clear.visible = false;
         this.trial1.clear.visible = false;
         this.trial2.clear.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",10) >= 1)
         {
            this.level1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",11) >= 1)
         {
            this.level2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",12) >= 1)
         {
            this.level3.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",7) >= 1)
         {
            this.extra1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",8) >= 1)
         {
            this.extra2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("trial",4) >= 1)
         {
            this.trial1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("trial",5) >= 1)
         {
            this.trial2.clear.visible = true;
         }
         this.confirmBattle = new WorldMapAreaConfirm(this.mGF,"","");
      }
      
      public function destroy() : *
      {
         if(this.confirmBattle)
         {
            this.confirmBattle.destroy();
         }
         this.confirmBattle = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.level1.removeEventListener(MouseEvent.CLICK,this.level1Click);
         this.level2.removeEventListener(MouseEvent.CLICK,this.level2Click);
         this.level3.removeEventListener(MouseEvent.CLICK,this.level3Click);
         this.extra1.removeEventListener(MouseEvent.CLICK,this.extra1Click);
         this.extra2.removeEventListener(MouseEvent.CLICK,this.extra2Click);
         this.trial1.removeEventListener(MouseEvent.CLICK,this.trial1Click);
         this.trial2.removeEventListener(MouseEvent.CLICK,this.trial2Click);
         this.btn_formation.removeEventListener(MouseEvent.CLICK,this.formationClick);
         this.btn_achievement.removeEventListener(MouseEvent.CLICK,this.achievementClick);
         this.btn_credit.removeEventListener(MouseEvent.CLICK,this.creditClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_option.removeEventListener(MouseEvent.CLICK,this.optionClick);
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.backClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy world ... ok !");
      }
      
      private function formationClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_mc();
         _loc2_.init(this.mGF);
      }
      
      private function achievementClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_achievement_mc();
         _loc2_.init(this.mGF);
      }
      
      private function creditClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_credit_mc();
         _loc2_.init(this.mGF);
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function optionClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_option_mc();
         _loc2_.init(this.mGF);
      }
      
      private function backClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.confirmBattle.isOk())
         {
            _loc2_ = new battle_mc();
            _loc2_.init(this.mGF,this.stageID);
            this.destroy();
         }
      }
      
      private function level1Click(param1:MouseEvent) : void
      {
         this.stageID = 10;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 10 - The Death Awaits");
         this.confirmBattle.setDesc("The noble Vampires of the sunless land were preparing your ships when an \'ambassador\' from across the Hellsgate arrived. \'Hundreds and thousands of deaths wouldn\'t stop you, so I decided to pay you a visit myself.\' \nDifficulty: Hard");
         this.confirmBattle.setTarget("Kill the Death");
      }
      
      private function level2Click(param1:MouseEvent) : void
      {
         this.stageID = 11;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 11 - Primal Beast");
         this.confirmBattle.setDesc("The mighty horsed Paladins were enthralled by the King of Beasts who\'ve trampled the world from its beginning to the end. It decided to stop you - the one who wants to prevent the end from happening. \nDifficulty: Hard");
         this.confirmBattle.setTarget("Slay the King of Beasts");
      }
      
      private function level3Click(param1:MouseEvent) : void
      {
         this.stageID = 12;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 12 - The Hellsgate");
         this.confirmBattle.setDesc("The guardians stand between you and your objective: The Hellsgate that will doom the world. A guest from the upper plane, a Divine Angel, observes to record the fate of this world. This is the final battle! \nDifficulty: Hard");
         this.confirmBattle.setTarget("Destroy the King of Hell");
      }
      
      private function extra1Click(param1:MouseEvent) : void
      {
         this.stageID = 37;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 7 - Angel of Destruction");
         this.confirmBattle.setDesc("A fallen Angel refused to serve her divine creator and has been building an army for rebellion and subdued multiple Deaths. You might remember one of them as the undying \'ambassador\'. \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Slay the fallen Angel");
      }
      
      private function extra2Click(param1:MouseEvent) : void
      {
         this.stageID = 38;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 8 - Hot Demon Party");
         this.confirmBattle.setDesc("A creature called Inferno has been burning forests of the archipelago into volcanic hell similar to The Blight. Succubi gathered to join his hot fiery party, but it\'s getting boring lately. \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Slay the Inferno");
      }
      
      private function trial1Click(param1:MouseEvent) : void
      {
         this.stageID = 54;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Trial 4 - Undying Primal");
         this.confirmBattle.setDesc("The Power Goblins botched another mad experiment, and the King of Beasts\' corpse has awoken to absorb the life force of the world! A Divine Angel summoned you to help save this world once more, and promised her service to you as a reward. \nDifficulty: Extremely Hard");
         this.confirmBattle.setTarget("Slay the Undead Beast King");
      }
      
      private function trial2Click(param1:MouseEvent) : void
      {
         this.stageID = 55;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Trial 5 - The End Of Hope");
         this.confirmBattle.setDesc("From the once-powerful Amazon swordwarrior tribes, there was a legend; of a hero like you who found and faced the Hellsgate, but refused its temptation and decided to wander all alone for eternity... \nDifficulty: Extremely Hard");
         this.confirmBattle.setTarget("Defeat the wandering swordsmaster");
      }
   }
}

